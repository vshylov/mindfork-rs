//! Provisioning of Python-sandbox assets (`mindfork sandbox setup`, Phase 2 —
//! [docs/research/python-wasmer-sandbox.md](../../docs/research/python-wasmer-sandbox.md)).
//! Downloads into `data/sandbox/`: the `wasmer` binary (a platform tar.gz from GitHub),
//! `python.webc` (via `wasmer` itself), package wheels (the native ones — numpy, pandas,
//! lxml, pillow, matplotlib, … — from the wasix index, pure Python from PyPI) — all via a
//! **lock list with exact URL + sha256** ([`WHEEL_LOCK`], resilient to "latest").
//! Provisioning is idempotent; the network layer is thin, the logic is pure/testable.
//!
//! `features` layer: no TUI (the CLI command prints progress to stdout). The binary's
//! layout after unpacking matches what `shared::sandbox` looks for (the shared
//! resolver [`crate::shared::sandbox::locate_wasmer`]).

use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use futures_util::StreamExt;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

use crate::shared::i18n::Locale;
use crate::shared::sandbox::{SandboxRunner, WasmerSandbox, locate_wasmer};

/// The `wasmer` version the lock list is pinned to (GitHub release tag `v<...>`).
pub const WASMER_VERSION: &str = "7.2.0";
/// The CPython package in the Wasmer registry (downloaded into `python.webc`).
///
/// **The package's number is not the interpreter's.** `3.13.20` holds CPython 3.13.15;
/// `3.13.5`, pinned here until December 2026, held **3.13.0rc2** — a release candidate of
/// September 2024 — with OpenSSL 3.5.1. Ask the interpreter: `sys.version`
/// (`runs_real_python_in_sandbox` refuses a pre-release).
///
/// **The `=` is load-bearing.** A wasmer package selector is a semver *range*,
/// not a pin. Measured against the live registry, 2026-12-25:
///
/// | Selector | Resolves to |
/// |---|---|
/// | `python/python` | 3.13.20 |
/// | `python/python@3.13.5` | **3.13.20** |
/// | `python/python@=3.13.5` | 3.13.5 |
///
/// What made that matter: the registry published 3.13.15/16/17 on 18–21 August
/// 2026, built with a WebAssembly feature (wide arithmetic) that the V8 in
/// [`WASMER_VERSION`] does not compile, and every fresh `sandbox setup` followed the
/// range to them and produced a sandbox that could not run Python at all:
/// `Validate("Failed to create V8 module: null module reference returned from
/// V8")`. Builds since 3.13.18 leave the feature out.
///
/// Bumping it means downloading the candidate and running the sandbox smokes against a
/// **freshly provisioned** directory: an existing sandbox keeps working across a bad
/// publish, so only a fresh one can tell you. Look at the unpacked manifest as well —
/// 3.13.20 brought a dependency ([`with_site_packages`]).
const PYTHON_PACKAGE: &str = "python/python@=3.13.20";
/// sha256 of the `python.webc` that [`PYTHON_PACKAGE`] resolves to.
///
/// It is checked on the **finished file**, not on a download, because this one
/// asset is fetched by the `wasmer` binary rather than by our client: there is
/// no URL for the lock list to pin. Until this constant existed the only
/// post-condition was that the file had been created, which was the single gap
/// in the promise SECURITY.md makes about this command
/// ([docs/research/code-signing.md](../../docs/research/code-signing.md) §3.2).
const PYTHON_PACKAGE_SHA256: &str =
    "a9fa8202f1bf6a4eca8d31ee5f2b1970c8f45af5c5520cc954d28a133333d8e7";
/// User-Agent for downloads (GitHub/PyPI sometimes reject an empty UA).
const USER_AGENT: &str = "mindfork-sandbox-setup";

/// A platform `wasmer` archive from GitHub (tar.gz). `os`/`arch` — from
/// [`std::env::consts`]. Unpacked whole into `<dir>/wasmer-dist/`.
struct PlatformArchive {
    os: &'static str,
    arch: &'static str,
    url: &'static str,
    sha256: &'static str,
}

/// Lock list of `wasmer` v7.2.0 archives (sha256 — from GitHub release assets `digest`).
const ARCHIVES: &[PlatformArchive] = &[
    PlatformArchive {
        os: "windows",
        arch: "x86_64",
        url: "https://github.com/wasmerio/wasmer/releases/download/v7.2.0/wasmer-windows-amd64.tar.gz",
        sha256: "140cc0085f97f2b0150c6803051fad4fe379d7b79ade819283e1f174d0148c48",
    },
    PlatformArchive {
        os: "linux",
        arch: "x86_64",
        url: "https://github.com/wasmerio/wasmer/releases/download/v7.2.0/wasmer-linux-amd64.tar.gz",
        sha256: "fce71a4b0d504b9925e2461d1368b24cce60001111edb3fa871df8187a8a40f2",
    },
    PlatformArchive {
        os: "linux",
        arch: "aarch64",
        url: "https://github.com/wasmerio/wasmer/releases/download/v7.2.0/wasmer-linux-aarch64.tar.gz",
        sha256: "e0033919790592b38410ea38e9b327f3c17ebb355e40f3f6db5191bad5ec3b31",
    },
    PlatformArchive {
        os: "macos",
        arch: "aarch64",
        url: "https://github.com/wasmerio/wasmer/releases/download/v7.2.0/wasmer-darwin-arm64.tar.gz",
        sha256: "b1f087a7472d30e4a61cd7918925a69daacf304b50d67d511326b09e1847b2a4",
    },
];

/// A Python-package wheel (`.whl` = zip): one row of [`WHEEL_LOCK`]. `dir` — the
/// package's directory name in `site-packages`.
struct Wheel {
    dir: &'static str,
    url: &'static str,
    sha256: &'static str,
}

impl Wheel {
    /// `<name>-<version>`: the first two fields of the wheel's file name, which are also
    /// the stem of the `.dist-info` directory it unpacks (the wheel format's own rule;
    /// checked against every wheel of the lock).
    fn release(&self) -> &'static str {
        let file = self.url.rsplit('/').next().unwrap_or(self.url);
        match file.match_indices('-').nth(1) {
            Some((end, _)) => &file[..end],
            None => file,
        }
    }

    /// Whether `site` holds **this version** of the package, whole. The `RECORD` answers
    /// both: its directory is named by the version, and it is the last file of a wheel,
    /// so an unpacking cut short leaves none. The package's directory alone answers
    /// neither — it is what this once asked, and a version the lock moved then never
    /// reached a sandbox that was already set up.
    fn is_installed(&self, site: &Path) -> bool {
        let record = format!("{}.dist-info/RECORD", self.release());
        site.join(self.dir).exists() && site.join(record).is_file()
    }
}

/// Lock list of wheels, one per row: `<dir> <sha256> <url>`; `#` starts a comment.
///
/// Native wheels (`cp313-wasix_wasm32`) come from `pythonindex.wasix.org`, pure ones
/// (`py3-none-any`) from PyPI; versions are pinned and the sha256 is the index's or
/// PyPI's own. `dir` is the name the wheel creates in `site-packages`, **not** the
/// distribution name (`bs4`, `PIL`, `yaml`, `fontTools`, a single-module `six.py`) —
/// taken from a listing of each wheel, because a wrong one never matches and every
/// `setup` would download that wheel again.
///
/// Moving a row to another version is all an update takes: `setup` compares versions
/// ([`Wheel::is_installed`]) and replaces the package an existing sandbox holds. Two pins
/// are held back on purpose: mpmath (below) and python-dateutil, whose 4.0 rewrites the
/// parser under pandas 2.3 and closes nothing.
///
/// One string rather than a slice of struct literals: rows of one shape are what the
/// duplication gate reads as sliding self-duplication (docs/lessons.md §2), and the
/// rows are data. [`wheels`] parses it; `every_lock_row_parses` pins that each row does.
const WHEEL_LOCK: &str = r"
# numpy and pandas (native), with pandas' pure dependencies
numpy f2abcba47de3063e00fd960b17058bf14954fb3485e58153ba6925447d28af55 https://pythonindex.wasix.org/packages/numpy-2.3.2-cp313-cp313-wasix_wasm32.whl
pandas 9b7d0e64cd3bebe36dedb4a2d888a0df6dbc50a53011c2d6e96d4dac95eadd67 https://pythonindex.wasix.org/packages/pandas-2.3.2-cp313-cp313-wasix_wasm32.whl
dateutil a8b2bc7bffae282281c8140a97d3aa9c14da0b136dfe83f850eea9a5f7470427 https://files.pythonhosted.org/packages/ec/57/56b9bcc3c9c6a792fcbaf139543cee77261f3651ca9da0c93f5c1221264b/python_dateutil-2.9.0.post0-py2.py3-none-any.whl
six.py 4721f391ed90541fddacab5acf947aa0d3dc7d27b2e1e8eda2be8970586c3274 https://files.pythonhosted.org/packages/b7/ce/149a00dd41f10bc29e5921b496af8b574d8413afcd5e30dfa0ed46c2cc5e/six-1.17.0-py2.py3-none-any.whl
pytz 7fed3fee8fd6bd4a2b7b75a8d56021d0624127bf69bd5691f115db929ac570b3 https://files.pythonhosted.org/packages/b6/25/564f3fc5b70c1398d706c51f2b1470d0ea0b1b2f96fee67877b6f5bdf3b6/pytz-2026.6-py2.py3-none-any.whl
tzdata 0a10eec6e13ef16b627fabed9a5f2ba61a62b1c67f327305f4e7e412a70b4aec https://files.pythonhosted.org/packages/0a/66/9a06c2227fedfd4919f0eaaa8b94377d9730882a7e4f95823c9a331ab5e1/tzdata-2026.6-py2.py3-none-any.whl

# requests and its stack
requests 2a0d60c172f83ac6ab31e4554906c0f3b3588d37b5cb939b1c061f4907e278e0 https://files.pythonhosted.org/packages/a0/f4/c67b0b3f1b9245e8d266f0f112c500d50e5b4e83cb6f3b71b6528104182a/requests-2.34.2-py3-none-any.whl
urllib3 12e17a1ecf5a4b92c85b50e43c624b039033bf0ffadb98f77cd8e53fa57b0435 https://files.pythonhosted.org/packages/2a/6c/4df62db7d535c9b55abf7dfc92f86f15234eb82f7f45ce9ffc2be9f70743/urllib3-2.8.1-py3-none-any.whl
certifi 7422df25243767b9877031a2248cb14d09ddac9beee846f4cef3d5c9191d488f https://files.pythonhosted.org/packages/6d/39/5eec3296860b94ac20bb8ed807725b88f6adfab3f343df592afd975f5f86/certifi-2026.11.20-py3-none-any.whl
idna 31a31af1332d71003834bba75d6ace36b5c68932a27e803d745d3fb0e78988e4 https://files.pythonhosted.org/packages/30/a7/caf58945e4b58d65a2e1600a58874c054186ed409c4ea39de423a0862dcb/idna-3.22-py3-none-any.whl
charset_normalizer 96e268b0cbda016ac519513294fcd17032264085b600abaac58b93049477e132 https://files.pythonhosted.org/packages/d2/0d/07ab8eb9b7015274353eac2add4067bde1ab1b51912bbae505392905eedd/charset_normalizer-3.5.3-py3-none-any.whl

# beautifulsoup4 (the package directory is bs4) with its dependencies, and lxml, its fast parser
bs4 d6f88de62e1d4e38ecb1077eb9724cd0eff29d2a08ca16a401e9b9e93f117cf9 https://files.pythonhosted.org/packages/88/c6/92fcd42f1ba33e1184263f25bfabf3d27c383410470f169e4b8163bf9c17/beautifulsoup4-4.15.0-py3-none-any.whl
soupsieve 85558f511c7d71e6695637939f3ff5997d54100abeca44df0d02903fe9368808 https://files.pythonhosted.org/packages/68/61/738a07f9d9db838bb0b81d3c99f3e0c812cbff141863174fcd6d5dea5517/soupsieve-4.1.6-py3-none-any.whl
typing_extensions.py 481caa481374e813c1b176ada14e97f1f67a4539ce9cfeb3f350d78d6370c2e8 https://files.pythonhosted.org/packages/49/d3/b8441a820a491ddfc024b0b0cf0393375b75ea13866d9c66727e54c2fc80/typing_extensions-4.16.0-py3-none-any.whl
lxml e291262d4c8b3ff77b96192b1792217172a5b7ed9bc72d116681eb1cc1b3b0f2 https://pythonindex.wasix.org/packages/lxml-6.0.0-cp313-cp313-wasix_wasm32.whl

# symbolic maths (mpmath stays below 1.4: sympy 1.14 requires it), graphs, text tables
sympy e091cc3e99d2141a0ba2847328f5479b05d94a6635cb96148ccb3f34671bd8f5 https://files.pythonhosted.org/packages/a2/09/77d55d46fd61b4a135c444fc97158ef34a095e5681d0a6c10b75bf356191/sympy-1.14.0-py3-none-any.whl
mpmath a0b2b9fe80bbcd81a6647ff13108738cfb482d481d826cc0e02f5b35e5c88d2c https://files.pythonhosted.org/packages/43/e3/7d92a15f894aa0c9c4b49b8ee9ac9850d6e63b03c9c32c0367a13ae62209/mpmath-1.3.0-py3-none-any.whl
networkx e3fd2c13a7814cee3746340d8d7f8598a67f16a58bf47fb7f8793fab6efca1b0 https://files.pythonhosted.org/packages/7e/cd/fe58041e9011f307c490e3e17dd48cc516448f7c698a3f2d9d9d65d7e6a8/networkx-3.7-py3-none-any.whl
tabulate f0b0622e567335c8fabaaa659f1b33bcb6ddfe2e496071b743aa113f8774f2d3 https://files.pythonhosted.org/packages/99/55/db07de81b5c630da5cbf5c7df646580ca26dfaefa593667fc6f2fe016d2e/tabulate-0.10.0-py3-none-any.whl

# documents and data formats
openpyxl 5282c12b107bffeef825f4617dc029afaf41d0ea60823bbb665ef3079dc79de2 https://files.pythonhosted.org/packages/c0/da/977ded879c29cbd04de313843e76868e6e13408a94ed6b987245dc7c8506/openpyxl-3.1.5-py2.py3-none-any.whl
et_xmlfile 7a91720bc756843502c3b7504c77b8fe44217c85c537d85037f0f536151b2caa https://files.pythonhosted.org/packages/c1/8b/5fe2cc11fee489817272089c4203e679c63b570a5aaeb18d852ae3cbba6a/et_xmlfile-2.0.0-py3-none-any.whl
pypdf 50c057d2928b337757944aff50d9da4f72666381f9f94f3684f490f1380bd3f7 https://files.pythonhosted.org/packages/22/9e/d1dfa9f3fe72390050fff365c34137aab93f9d46771046fdd33ba0281ada/pypdf-7.4.2-py3-none-any.whl
yaml 4f50fc46ee0b3cf07ec2fd1ac9c2673112f612d7620d3e6e9cbb4ee936f09613 https://pythonindex.wasix.org/packages/pyyaml-6.0.2-cp313-cp313-wasix_wasm32.whl
regex e34127cee917b9e253a6491a9bf97933c0dd8cc7a780ae2f330b3a4155fa6942 https://pythonindex.wasix.org/packages/regex-2025.7.31-cp313-cp313-wasix_wasm32.whl
feedparser e35e3f760151b0c3b22cac9684155cae186a233e16c49bcbc6c49e91e3131137 https://files.pythonhosted.org/packages/7f/61/f04912e63702e73fb2a378f9c0a1ad9eb17a334a11a6b3fe1daa593903c2/feedparser-6.0.14-py3-none-any.whl
feedparser_sgmllib 291234ce8ef9c212f25736a006b38c2cda22efa06ac1b1965290c96cde32b19e https://files.pythonhosted.org/packages/47/97/c6acb712f0e194ca16f249a7a6b8760c39098e49a96104b135721694386c/feedparser_sgmllib-2.2.0-py3-none-any.whl

# images and charts: pillow (the package directory is PIL), matplotlib with its dependencies
PIL 01027bc1330d8e42ac00bb48f7529b4615b1fe7569ac224ac24454cbed15102d https://pythonindex.wasix.org/packages/pillow-11.3.0-cp313-cp313-wasix_wasm32.whl
matplotlib fa226ffdbd88bbda1ef5f894f944d4abaffbfe66b134259331e7fed8e960e86f https://pythonindex.wasix.org/packages/matplotlib-3.10.6-cp313-cp313-wasix_wasm32.whl
contourpy 25d7b4511bda7f6a70a3c0094d915a40be4794ca7cc05366bdd71351b45507db https://pythonindex.wasix.org/packages/contourpy-1.3.3-cp313-cp313-wasix_wasm32.whl
kiwisolver 2c0a040c9d944a12eefb9a086c2037443f617085af0434516cfe254fb5220ec8 https://pythonindex.wasix.org/packages/kiwisolver-1.4.9-cp313-cp313-wasix_wasm32.whl
cycler 85cef7cff222d8644161529808465972e51340599459b8ac3ccbac5a854e0d30 https://files.pythonhosted.org/packages/e7/05/c19819d5e3d95294a6f5947fb9b9629efb316b96de511b418c53d245aae6/cycler-0.12.1-py3-none-any.whl
fontTools 20e9dfac71694d9eeae48bb53c877bdf43b914794d69a769940728a1929cc835 https://files.pythonhosted.org/packages/43/ef/3575cacafe63d7d78b639e815bb3637cd0a66c6365efc5aed636a92cdb12/fonttools-4.69.1-py3-none-any.whl
packaging 81383611a09c1bc0b08b76e0fd5829d7c6824c65b27a6aee339da133f4233ea2 https://files.pythonhosted.org/packages/ba/7b/5504f91c9c2733f693d7759e50ede5d27119d4da7e5836c46d3b5ff81d56/packaging-26.4-py3-none-any.whl
pyparsing 908d480b884e4c8418067f47abf4c4a90ac920b2b4e9436d6ca18080337b2dac https://files.pythonhosted.org/packages/ec/8b/ce4d6756098c77d74e9a6d7c9c3f705d72c66f9e05f4af7a0305c6a2dbb3/pyparsing-3.3.4-py3-none-any.whl
";

/// The rows of [`WHEEL_LOCK`]. A row that does not split into exactly three fields
/// is skipped rather than failing a user's `setup` — `every_lock_row_parses` is what
/// keeps that from ever happening silently.
fn wheels() -> impl Iterator<Item = Wheel> {
    WHEEL_LOCK
        .lines()
        .map(str::trim)
        .filter(|row| !row.is_empty() && !row.starts_with('#'))
        .filter_map(|row| {
            let mut fields = row.split_whitespace();
            let (dir, sha256, url) = (fields.next()?, fields.next()?, fields.next()?);
            fields
                .next()
                .is_none()
                .then_some(Wheel { dir, url, sha256 })
        })
}

/// Provisioning options.
#[derive(Debug, Clone, Default)]
pub struct SetupOptions {
    /// Re-download/reinstall everything, even if already present.
    pub force: bool,
}

/// Provisions the whole sandbox into the `dir` directory (`data/sandbox/`). `progress` — a
/// string callback for stdout. Idempotent: already-installed assets are skipped (unless `force`).
pub async fn setup(
    dir: &Path,
    opts: &SetupOptions,
    loc: &Locale,
    mut progress: impl FnMut(&str),
) -> Result<()> {
    tokio::fs::create_dir_all(dir).await.with_context(|| {
        loc.tf(
            "sandbox.setup.mkdir",
            &[("path", &dir.display().to_string())],
        )
    })?;
    let client = http_client(loc)?;

    let wasmer = ensure_wasmer(&client, dir, opts, loc, &mut progress).await?;
    ensure_python_webc(dir, &wasmer, opts, loc, &mut progress).await?;
    ensure_wheels(&client, dir, opts, loc, &mut progress).await?;
    warmup(dir, loc, &mut progress).await;
    // Pack, start, *then* install. The three are separate steps because the order is the
    // guarantee: until the candidate has run, the image the runtime picks up is still the
    // one that worked yesterday.
    pack_image(dir, &wasmer, loc, &mut progress).await?;
    verify_image(dir, loc, &mut progress).await?;
    install_image(dir, loc, &mut progress).await?;

    progress(loc.t("sandbox.setup.done"));
    Ok(())
}

/// What [`warmup`] runs. It fills two different caches:
/// - the **bytecode**: `compileall` writes `__pycache__` for the whole of
///   `site-packages` (test directories skipped). Measured, that is most of a cold first
///   call — sympy took 6.6 s to import cold and 0.6 s warm, the starter set ~17 s
///   against 3.9 s;
/// - the **compiled native modules** in `<dir>/cache`: importing each native wheel,
///   and drawing one matplotlib figure with text (its Agg and FreeType modules), compiles
///   each `.so` once.
///
/// Measured on a fresh cache: ~40 s in all, 28.6 s of it `compileall`. `PYTHONPATH` is
/// where the runtime mounts `site-packages`, so the guest layout is not repeated here.
const WARMUP_SCRIPT: &str = r"
import compileall, io, os, re
compileall.compile_dir(os.environ['PYTHONPATH'], quiet=2, workers=1, rx=re.compile(r'/tests?/'))
import pandas, lxml.etree, lxml.html, yaml, regex, PIL.Image, kiwisolver, contourpy
import matplotlib.pyplot as plt
fig, ax = plt.subplots()
ax.set_title('warmup')
fig.savefig(io.BytesIO(), format='png')
";

/// The warmup's time limit: ~40 s measured on a desktop, and a slow machine gets
/// several times that before the warmup is reported as partial.
const WARMUP_TIMEOUT: Duration = Duration::from_secs(600);

/// How long a local `wasmer package` step may run — `unpack` and `build`, measured at
/// seconds — before it is stopped. The warmup's generous margin: this bounds a step that
/// hangs, it does not time a slow disk.
const PACK_STEP_TIMEOUT: Duration = Duration::from_secs(600);

/// How long `wasmer package download` may run. The package is 61.7 MB, so this bounds a
/// registry that accepted the connection and then stalled, while leaving a link of about
/// 300 kbit/s room to finish: past it the download is stopped, and the command says so
/// instead of waiting for ever.
const DOWNLOAD_TIMEOUT: Duration = Duration::from_secs(1800);

/// Warms the caches ([`WARMUP_SCRIPT`]) so the **first real tool call** is warm — no
/// multi-second compilation in front of the user (replaces the "first-run banner").
/// "Best effort": a warmup failure doesn't fail the install, and one cut short keeps
/// what it compiled (the interpreter is cached first, the bytecode file by file). Runs
/// through a real [`WasmerSandbox`] — over the `site-packages` *directory*
/// ([`WasmerSandbox::for_provisioning`]), because the bytecode has to be written where
/// [`pack_image`] packs from; the compilation cache it fills serves the image as well
/// (measured: the image's first imports after it were as warm as the directory's).
async fn warmup(dir: &Path, loc: &Locale, progress: &mut impl FnMut(&str)) {
    progress(loc.t("sandbox.setup.warmup.start"));
    let sb = WasmerSandbox::for_provisioning(dir.to_path_buf());
    let job = crate::shared::sandbox::SandboxJob::new(WARMUP_SCRIPT, false, WARMUP_TIMEOUT);
    match sb.run(job, loc).await {
        Ok(out) if out.exit_code == Some(0) => progress(loc.t("sandbox.setup.warmup.ok")),
        Ok(_) => progress(loc.t("sandbox.setup.warmup.partial")),
        Err(e) => progress(&loc.tf("sandbox.setup.warmup.skipped", &[("err", &e.to_string())])),
    }
}

/// Where [`pack_image`] assembles the image's package, inside the sandbox directory —
/// a sibling of `site-packages`, which is how the manifest's `../site-packages` finds it.
const IMAGE_STAGING: &str = "image-build";

/// The `name`/`version` the image's manifest gets when the unpacked CPython manifest has
/// none — `wasmer package build` names what it builds.
const IMAGE_PACKAGE_ID: &str = "name = \"mindfork/sandbox\"\nversion = \"1.0.0\"\n";

/// What [`verify_image`] imports: the heaviest native wheels, compiled by the warmup.
const VERIFY_SCRIPT: &str = "import numpy, pandas, lxml.etree, matplotlib.pyplot";

/// Packs CPython and `site-packages` into the sandbox image
/// ([`SANDBOX_IMAGE`](crate::shared::sandbox::SANDBOX_IMAGE)) — the only form the
/// runtime runs.
///
/// Mounted from the host, `site-packages` is writable from the guest (`wasmer` 7.2.0's
/// `--volume` has no read-only form), and a `sitecustomize.py` one call wrote there ran
/// inside the next. Inside a package the same directory is a volume: what the guest
/// writes there lands in memory and dies with the call. One self-contained package, not
/// a second one depending on `python/python`: resolving a dependency queries the
/// registry even with `--include-webc`, and on a fresh cache offline that run cannot
/// start at all (docs/journal/tools.md). Measured: packing takes seconds.
async fn pack_image(
    dir: &Path,
    wasmer: &Path,
    loc: &Locale,
    progress: &mut impl FnMut(&str),
) -> Result<()> {
    use std::ffi::OsStr;

    progress(loc.t("sandbox.setup.pack.start"));
    let io = |path: &str| loc.tf("sandbox.setup.pack.io", &[("path", path)]);
    let staging = dir.join(IMAGE_STAGING);
    let _ = tokio::fs::remove_dir_all(&staging).await;
    let python = dir.join("python.webc");
    let unpack: [&OsStr; 7] = [
        "package".as_ref(),
        "unpack".as_ref(),
        "--format".as_ref(),
        "package".as_ref(),
        "--out-dir".as_ref(),
        staging.as_os_str(),
        python.as_os_str(),
    ];
    wasmer_command(wasmer, &unpack, PACK_STEP_TIMEOUT, loc).await?;

    let manifest_path = staging.join("wasmer.toml");
    let shown = manifest_path.display().to_string();
    let manifest = tokio::fs::read_to_string(&manifest_path)
        .await
        .with_context(|| io(&shown))?;
    let manifest = with_site_packages(&manifest).ok_or_else(|| {
        anyhow::anyhow!(
            "{}",
            loc.tf("sandbox.setup.pack.manifest", &[("path", &shown)])
        )
    })?;
    tokio::fs::write(&manifest_path, manifest)
        .await
        .with_context(|| io(&shown))?;

    // Built beside the installed image and renamed over it only once it has been started
    // ([`install_image`]), so neither an interrupted build nor an image that does not run
    // can become the one the runtime picks up.
    let partial = dir.join(partial_image());
    let build: [&OsStr; 5] = [
        "package".as_ref(),
        "build".as_ref(),
        staging.as_os_str(),
        "-o".as_ref(),
        partial.as_os_str(),
    ];
    wasmer_command(wasmer, &build, PACK_STEP_TIMEOUT, loc).await?;
    let _ = tokio::fs::remove_dir_all(&staging).await;
    progress(&loc.tf(
        "sandbox.setup.pack.done",
        &[("path", &partial.display().to_string())],
    ));
    Ok(())
}

/// The freshly packed image, before it is installed: [`pack_image`] builds here and
/// [`verify_image`] starts *this* file, so a candidate that does not run never replaces a
/// sandbox that does.
fn partial_image() -> String {
    format!("{}.partial", crate::shared::sandbox::SANDBOX_IMAGE)
}

/// Renames the verified candidate over the installed image — the last step of `setup`, and
/// the only one that touches what the runtime will pick up.
///
/// Ordering is the whole point. Installing first and verifying after (which is what this
/// did) meant a failed verification left the broken image in place **and** destroyed the
/// one it replaced, while `WasmerSandbox::plan` — which asks only whether the file exists —
/// went on reporting the sandbox ready, so every call in every chat failed at launch.
async fn install_image(dir: &Path, loc: &Locale, progress: &mut impl FnMut(&str)) -> Result<()> {
    use crate::shared::sandbox::SANDBOX_IMAGE;
    let image = dir.join(SANDBOX_IMAGE);
    let shown = image.display().to_string();
    tokio::fs::rename(dir.join(partial_image()), &image)
        .await
        .with_context(|| loc.tf("sandbox.setup.pack.io", &[("path", &shown.clone() as &str)]))?;
    progress(&loc.tf("sandbox.setup.install.done", &[("path", &shown)]));
    Ok(())
}

/// The unpacked CPython manifest with `site-packages` added as a volume at
/// [`GUEST_SITE`](crate::shared::sandbox::GUEST_SITE) — relative to [`IMAGE_STAGING`],
/// where the manifest sits — plus a `name`/`version` where `[package]` has none, and
/// **without its dependencies**. `None` when there is no `[fs]` table to extend: a
/// `python.webc` of another shape than the pinned one, which this does not guess at.
///
/// The pinned package depends on `wasmer/bash`, any version. Left in, the image is no
/// longer self-contained: every start resolves the dependency in the registry — measured,
/// an image with it does not start offline — and what it resolves to is pinned by nobody.
/// What goes with it is a shell for `subprocess`, which the sandbox never had.
fn with_site_packages(manifest: &str) -> Option<String> {
    use crate::shared::sandbox::GUEST_SITE;

    let named = package_is_named(manifest);
    let mut out = String::with_capacity(manifest.len() + 128);
    let mut volume = false;
    let mut dependencies = false;
    for line in manifest.lines() {
        if line.starts_with('[') {
            dependencies = line.trim() == "[dependencies]";
        }
        if dependencies {
            continue;
        }
        out.push_str(line);
        out.push('\n');
        match line.trim() {
            "[package]" if !named => out.push_str(IMAGE_PACKAGE_ID),
            "[fs]" => {
                out.push_str(&format!("\"{GUEST_SITE}\" = \"../site-packages\"\n"));
                volume = true;
            }
            _ => {}
        }
    }
    volume.then_some(out)
}

/// Whether the manifest's `[package]` table already has a `name` — `[[module]]` and
/// `[[command]]` carry names of their own, so only that one table counts.
fn package_is_named(manifest: &str) -> bool {
    manifest
        .lines()
        .map(str::trim)
        .skip_while(|l| *l != "[package]")
        .skip(1)
        .take_while(|l| !l.starts_with('['))
        .any(|l| l.starts_with("name"))
}

/// Starts the packed image once and imports what the warmup compiled. The runtime runs
/// nothing but the image, so one that does not start leaves no sandbox at all — which
/// has to fail `setup`, not the first call in a chat.
async fn verify_image(dir: &Path, loc: &Locale, progress: &mut impl FnMut(&str)) -> Result<()> {
    let candidate = partial_image();
    let sb = WasmerSandbox::for_candidate(dir.to_path_buf(), &candidate);
    let job = crate::shared::sandbox::SandboxJob::new(VERIFY_SCRIPT, false, WARMUP_TIMEOUT);
    let out = sb.run(job, loc).await?;
    if out.exit_code == Some(0) {
        progress(loc.t("sandbox.setup.verify.ok"));
        return Ok(());
    }
    // Nothing is installed, so the rejected candidate is only a large file nobody reads.
    let _ = tokio::fs::remove_file(dir.join(&candidate)).await;
    // A timeout has the same shape as a failure — `SandboxOutput::default` carries no exit
    // code — and it is the one case with an empty stderr, so the message would be blank
    // exactly where the cause is the 600 s limit. Say which of the two it was.
    if out.timed_out {
        bail!(
            "{}",
            loc.tf(
                "sandbox.setup.verify.timeout",
                &[("secs", &WARMUP_TIMEOUT.as_secs().to_string())]
            )
        );
    }
    let detail = match out.stderr.trim() {
        "" => out.stdout.trim(),
        stderr => stderr,
    };
    bail!(
        "{}",
        loc.tf("sandbox.setup.verify.failed", &[("detail", detail)])
    );
}

/// Runs `cmd` to completion under `limit`; `None` once the limit has passed. The process
/// is killed as the future is dropped (`kill_on_drop`), so a stopped step leaves nothing
/// running behind the command that reported it.
async fn bounded_output(
    mut cmd: tokio::process::Command,
    limit: Duration,
) -> Option<std::io::Result<std::process::Output>> {
    cmd.kill_on_drop(true);
    tokio::time::timeout(limit, cmd.output()).await.ok()
}

/// The error a stopped step reports: which subcommand, and how long it was given.
fn stopped(command: &str, limit: Duration, loc: &Locale) -> anyhow::Error {
    anyhow::anyhow!(
        "{}",
        loc.tf(
            "sandbox.setup.wasmer.timeout",
            &[("command", command), ("secs", &limit.as_secs().to_string())],
        )
    )
}

/// Runs one `wasmer` subcommand to completion within `limit`. A non-zero exit is an error
/// naming the subcommand and carrying its stderr, and so is a step that does not finish:
/// before the limit, a `wasmer` that stalled hung `sandbox setup` with nothing on screen.
async fn wasmer_command(
    wasmer: &Path,
    args: &[&std::ffi::OsStr],
    limit: Duration,
    loc: &Locale,
) -> Result<()> {
    let command: Vec<_> = args.iter().take(2).map(|a| a.to_string_lossy()).collect();
    let command = command.join(" ");
    let mut cmd = tokio::process::Command::new(wasmer);
    cmd.args(args);
    let out = bounded_output(cmd, limit)
        .await
        .ok_or_else(|| stopped(&command, limit, loc))?
        .with_context(|| {
            loc.tf(
                "sandbox.setup.pack.run",
                &[("path", &wasmer.display().to_string())],
            )
        })?;
    if !out.status.success() {
        bail!(
            "{}",
            loc.tf(
                "sandbox.setup.pack.failed",
                &[
                    ("command", &command),
                    ("stderr", String::from_utf8_lossy(&out.stderr).trim()),
                ],
            )
        );
    }
    Ok(())
}

/// The `wasmer` archive for platform `(os, arch)` (pure, testable).
fn archive_for(os: &str, arch: &str) -> Option<&'static PlatformArchive> {
    ARCHIVES.iter().find(|a| a.os == os && a.arch == arch)
}

/// Ensures the `wasmer` binary is present in `dir`; returns its path.
async fn ensure_wasmer(
    client: &reqwest::Client,
    dir: &Path,
    opts: &SetupOptions,
    loc: &Locale,
    progress: &mut impl FnMut(&str),
) -> Result<PathBuf> {
    if !opts.force
        && let Some(bin) = locate_wasmer(dir)
    {
        progress(&loc.tf(
            "sandbox.setup.wasmer.present",
            &[("path", &bin.display().to_string())],
        ));
        return Ok(bin);
    }
    let arch = archive_for(std::env::consts::OS, std::env::consts::ARCH).ok_or_else(|| {
        anyhow::anyhow!(
            "{}",
            loc.tf(
                "sandbox.setup.wasmer.no_platform",
                &[
                    ("os", std::env::consts::OS),
                    ("arch", std::env::consts::ARCH),
                ],
            )
        )
    })?;

    let archive_path = dir.join("wasmer.tar.gz");
    progress(&loc.tf(
        "sandbox.setup.wasmer.downloading",
        &[
            ("version", WASMER_VERSION),
            ("os", arch.os),
            ("arch", arch.arch),
        ],
    ));
    download_to_file(client, arch.url, &archive_path, arch.sha256, loc, progress).await?;

    let dist = dir.join("wasmer-dist");
    progress(loc.t("sandbox.setup.wasmer.extracting"));
    // A clean reinstall of the unpack directory (resilient to a previous interrupted one).
    let _ = tokio::fs::remove_dir_all(&dist).await;
    extract_targz(&archive_path, &dist, loc)
        .with_context(|| loc.t("sandbox.setup.wasmer.extract_ctx").to_string())?;
    let _ = tokio::fs::remove_file(&archive_path).await;

    locate_wasmer(dir).ok_or_else(|| {
        anyhow::anyhow!(
            "{}",
            loc.tf(
                "sandbox.setup.wasmer.not_found",
                &[("path", &dist.display().to_string())],
            )
        )
    })
}

/// Ensures `python.webc` is present **and is the pinned build** (downloaded by
/// `wasmer` itself from the registry, verified here against
/// [`PYTHON_PACKAGE_SHA256`]).
///
/// A file that is present but does not match is replaced rather than refused:
/// this command is provisioning, and a stale or truncated asset is exactly what
/// it exists to fix. Only a *freshly downloaded* file that still mismatches is
/// fatal — at that point the registry is serving something other than what we
/// pinned, and continuing would defeat the check.
async fn ensure_python_webc(
    dir: &Path,
    wasmer: &Path,
    opts: &SetupOptions,
    loc: &Locale,
    progress: &mut impl FnMut(&str),
) -> Result<()> {
    let webc = dir.join("python.webc");
    if webc.is_file() && !opts.force {
        match verify_file_sha256(&webc, PYTHON_PACKAGE_SHA256, PYTHON_PACKAGE, loc).await {
            Ok(()) => {
                progress(loc.t("sandbox.setup.webc.present"));
                return Ok(());
            }
            Err(err) => {
                progress(&loc.tf("sandbox.setup.webc.stale", &[("reason", &err.to_string())]))
            }
        }
    }
    progress(&loc.tf("sandbox.setup.webc.downloading", &[("pkg", PYTHON_PACKAGE)]));
    // wasmer's home/cache — under the sandbox directory (self-contained, not in ~/.wasmer).
    let home = dir.join("wasmer-home");
    tokio::fs::create_dir_all(&home).await.ok();
    let mut download = tokio::process::Command::new(wasmer);
    download
        .arg("package")
        .arg("download")
        .arg(PYTHON_PACKAGE)
        .arg("-o")
        .arg(&webc)
        .arg("--wasmer-dir")
        .arg(&home);
    // A download that stops is refused like one that fails. A partial file it leaves is
    // replaced by the next run, whose checksum it cannot match.
    let out = bounded_output(download, DOWNLOAD_TIMEOUT)
        .await
        .ok_or_else(|| stopped("package download", DOWNLOAD_TIMEOUT, loc))?
        .with_context(|| {
            loc.tf(
                "sandbox.setup.webc.run",
                &[("path", &wasmer.display().to_string())],
            )
        })?;
    if !out.status.success() {
        bail!(
            "{}",
            loc.tf(
                "sandbox.setup.webc.failed",
                &[("stderr", String::from_utf8_lossy(&out.stderr).trim())],
            )
        );
    }
    anyhow::ensure!(
        webc.is_file(),
        "{}",
        loc.t("sandbox.setup.webc.not_created")
    );
    verify_file_sha256(&webc, PYTHON_PACKAGE_SHA256, PYTHON_PACKAGE, loc).await
}

/// Ensures `site-packages/` holds every wheel of the lock, at the lock's version. A
/// package at another version is replaced: the new wheel is downloaded and verified
/// first, then the old one's files go ([`remove_installed`]), then it is unpacked. The
/// sandbox the app runs is the packed image, which none of this touches.
async fn ensure_wheels(
    client: &reqwest::Client,
    dir: &Path,
    opts: &SetupOptions,
    loc: &Locale,
    progress: &mut impl FnMut(&str),
) -> Result<()> {
    let site = dir.join("site-packages");
    tokio::fs::create_dir_all(&site)
        .await
        .with_context(|| loc.t("sandbox.setup.wheels.mksite").to_string())?;
    for w in wheels() {
        if w.is_installed(&site) && !opts.force {
            progress(&loc.tf("sandbox.setup.wheels.present", &[("name", w.dir)]));
            continue;
        }
        progress(&loc.tf("sandbox.setup.wheels.downloading", &[("name", w.dir)]));
        let bytes = download_bytes(client, w.url, w.sha256, loc).await?;
        progress(&loc.tf("sandbox.setup.wheels.extracting", &[("name", w.dir)]));
        remove_installed(&site, &w)
            .with_context(|| loc.tf("sandbox.setup.wheels.remove", &[("name", w.dir)]))?;
        unpack_wheel(&bytes, &site, loc)
            .with_context(|| loc.tf("sandbox.setup.wheels.unpack", &[("name", w.dir)]))?;
    }
    Ok(())
}

/// An HTTP client with a User-Agent (rustls, as elsewhere in the project).
fn http_client(loc: &Locale) -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .user_agent(USER_AGENT)
        .build()
        .with_context(|| loc.t("sandbox.setup.http_client").to_string())
}

/// Streams `url` into the file `dest` (large archives aren't buffered in memory),
/// hashing sha256 on the fly; verifies it against `expected`.
async fn download_to_file(
    client: &reqwest::Client,
    url: &str,
    dest: &Path,
    expected: &str,
    loc: &Locale,
    progress: &mut impl FnMut(&str),
) -> Result<()> {
    let resp = client
        .get(url)
        .send()
        .await
        .with_context(|| loc.tf("sandbox.setup.request", &[("url", url)]))?
        .error_for_status()
        .with_context(|| loc.tf("sandbox.setup.download", &[("url", url)]))?;
    let total = resp.content_length();
    let mut file = tokio::fs::File::create(dest).await.with_context(|| {
        loc.tf(
            "sandbox.setup.create_file",
            &[("path", &dest.display().to_string())],
        )
    })?;
    let mut hasher = Sha256::new();
    let mut stream = resp.bytes_stream();
    let mut done: u64 = 0;
    let mut next_report: u64 = 32 * 1024 * 1024; // report every ~32 MB
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.with_context(|| loc.t("sandbox.setup.read_stream").to_string())?;
        hasher.update(&chunk);
        file.write_all(&chunk)
            .await
            .with_context(|| loc.t("sandbox.setup.write_file").to_string())?;
        done += chunk.len() as u64;
        if done >= next_report {
            match total {
                Some(t) => progress(&loc.tf(
                    "sandbox.setup.progress_bytes",
                    &[
                        ("done", &(done >> 20).to_string()),
                        ("total", &(t >> 20).to_string()),
                    ],
                )),
                None => progress(&loc.tf(
                    "sandbox.setup.progress_bytes_unknown",
                    &[("done", &(done >> 20).to_string())],
                )),
            }
            next_report += 32 * 1024 * 1024;
        }
    }
    file.flush()
        .await
        .with_context(|| loc.t("sandbox.setup.flush").to_string())?;
    verify_sha256(&hasher.finalize(), expected, url, loc)
}

/// Downloads `url` entirely into memory (small wheels), verifies sha256.
async fn download_bytes(
    client: &reqwest::Client,
    url: &str,
    expected: &str,
    loc: &Locale,
) -> Result<Vec<u8>> {
    let bytes = client
        .get(url)
        .send()
        .await
        .with_context(|| loc.tf("sandbox.setup.request", &[("url", url)]))?
        .error_for_status()
        .with_context(|| loc.tf("sandbox.setup.download", &[("url", url)]))?
        .bytes()
        .await
        .with_context(|| loc.t("sandbox.setup.read_body").to_string())?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    verify_sha256(&hasher.finalize(), expected, url, loc)?;
    Ok(bytes.to_vec())
}

/// Verifies a file already on disk against an expected sha256, streaming it in
/// chunks — `python.webc` is ~60 MB, and the two callers
/// ([`ensure_python_webc`]) have no bytes in hand to hash on the way past.
/// `label` names the subject in an error, the way a URL does for a download.
async fn verify_file_sha256(path: &Path, expected: &str, label: &str, loc: &Locale) -> Result<()> {
    use tokio::io::AsyncReadExt;

    let mut file = tokio::fs::File::open(path).await.with_context(|| {
        loc.tf(
            "sandbox.setup.open_file",
            &[("path", &path.display().to_string())],
        )
    })?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let read = file
            .read(&mut buf)
            .await
            .with_context(|| loc.t("sandbox.setup.read_file").to_string())?;
        if read == 0 {
            break;
        }
        hasher.update(&buf[..read]);
    }
    verify_sha256(&hasher.finalize(), expected, label, loc)
}

/// Verifies the hash (raw digest bytes) against the expected hex; the error names the URL.
fn verify_sha256(digest: &[u8], expected: &str, url: &str, loc: &Locale) -> Result<()> {
    let got = hex_lower(digest);
    if got.eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        bail!(
            "{}",
            loc.tf(
                "sandbox.setup.sha_mismatch",
                &[("url", url), ("expected", expected), ("got", &got)],
            )
        )
    }
}

/// Bytes → a hex string (lowercase), without the `hex` crate.
fn hex_lower(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
    s
}

/// Unpacks a tar.gz archive into the `dest` directory.
fn extract_targz(archive: &Path, dest: &Path, loc: &Locale) -> Result<()> {
    let file = std::fs::File::open(archive).with_context(|| {
        loc.tf(
            "sandbox.setup.open_archive",
            &[("path", &archive.display().to_string())],
        )
    })?;
    let gz = flate2::read::GzDecoder::new(std::io::BufReader::new(file));
    let mut ar = tar::Archive::new(gz);
    std::fs::create_dir_all(dest)?;
    ar.unpack(dest).with_context(|| {
        loc.tf(
            "sandbox.setup.extract_to",
            &[("path", &dest.display().to_string())],
        )
    })?;
    Ok(())
}

/// Removes whatever version of `wheel`'s package `site` holds, so that unpacking another
/// one over it leaves no module the new version dropped and no second `.dist-info` to
/// answer `importlib.metadata` with the old number.
///
/// The files come from the old version's own `RECORD`: a wheel may create more than its
/// main directory (matplotlib has `pylab.py` and `mpl_toolkits`), and may share one with
/// another package. The main directory then goes whole, which also covers an unpacking
/// that was cut short and left no `RECORD`.
fn remove_installed(site: &Path, wheel: &Wheel) -> std::io::Result<()> {
    let name = distribution(wheel.release());
    let mut infos = Vec::new();
    for entry in std::fs::read_dir(site)? {
        let entry = entry?.file_name();
        if let Some(release) = entry.to_str().and_then(|n| n.strip_suffix(".dist-info"))
            && distribution(release) == name
        {
            infos.push(site.join(&entry));
        }
    }
    for info in infos {
        remove_recorded(site, &info)?;
        remove_path(&info)?;
    }
    remove_path(&site.join(wheel.dir))
}

/// Removes the files `info`'s `RECORD` lists, the bytecode the warmup compiled beside
/// them, and the directories that leaves empty. No `RECORD` — nothing to go by, and
/// nothing is removed.
fn remove_recorded(site: &Path, info: &Path) -> std::io::Result<()> {
    let record = match std::fs::read_to_string(info.join("RECORD")) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => return Err(e),
    };
    let mut dirs = std::collections::BTreeSet::new();
    for file in record.lines().filter_map(recorded_path) {
        remove_path(&site.join(file))?;
        dirs.extend(
            file.ancestors()
                .skip(1)
                .filter(|d| !d.as_os_str().is_empty())
                .map(Path::to_path_buf),
        );
        remove_path(&site.join(file.with_file_name("__pycache__")))?;
    }
    // Deepest first; one that still holds something — another package's file — stays.
    for dir in dirs.iter().rev() {
        let _ = std::fs::remove_dir(site.join(dir));
    }
    Ok(())
}

/// The path in one line of a `RECORD` (`path,hash,size`). `None` for anything but a plain
/// relative path, so no line can name a file outside `site-packages`.
fn recorded_path(line: &str) -> Option<&Path> {
    let path = Path::new(line.rsplitn(3, ',').nth(2)?.trim_matches('"'));
    let plain = path
        .components()
        .all(|c| matches!(c, std::path::Component::Normal(_)));
    (plain && !path.as_os_str().is_empty()).then_some(path)
}

/// The distribution's name in a `<name>-<version>`, in the one spelling PyPI compares by:
/// `Foo.Bar_baz` and `foo-bar-baz` are the same package.
fn distribution(release: &str) -> String {
    let name = release.rsplit_once('-').map_or(release, |(name, _)| name);
    name.to_lowercase().replace(['_', '.'], "-")
}

/// Removes a file or a directory with its contents; one that is not there is not an error.
fn remove_path(path: &Path) -> std::io::Result<()> {
    let removed = if path.is_dir() {
        std::fs::remove_dir_all(path)
    } else {
        std::fs::remove_file(path)
    };
    match removed {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

/// Unpacks a wheel (zip) into the `site` directory (zip-slip protection via
/// `enclosed_name`, as in `features::backup`).
fn unpack_wheel(bytes: &[u8], site: &Path, loc: &Locale) -> Result<()> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))
        .with_context(|| loc.t("sandbox.setup.open_wheel").to_string())?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i)?;
        let Some(rel) = entry.enclosed_name() else {
            bail!(
                "{}",
                loc.tf(
                    "sandbox.setup.unsafe_wheel",
                    &[("name", &crate::features::backup::entry_name(&entry))]
                )
            );
        };
        let out = site.join(rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&out)?;
            continue;
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mut buf = Vec::with_capacity(entry.size() as usize);
        entry.read_to_end(&mut buf)?;
        std::fs::write(&out, &buf)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {

    /// The `=` in [`PYTHON_PACKAGE`] is not decoration: without it the selector
    /// is a semver range and the registry hands back the newest `3.13.x`, which
    /// is the exact shape that broke every fresh sandbox install in August 2026.
    /// This is here so that removing it fails a test instead of a user.
    #[test]
    fn the_python_package_is_pinned_exactly() {
        let (_name, version) = PYTHON_PACKAGE
            .split_once('@')
            .expect("the package must carry a version selector");
        assert!(
            version.starts_with('='),
            "`{PYTHON_PACKAGE}` is a semver *range*, not a pin - it resolves to the \
             newest matching version. Use `@=<version>`."
        );
    }

    use super::*;
    use crate::shared::i18n::{Lang, locale};

    /// The reference locale for tests (error texts aren't checked here — ru byte-for-byte).
    fn ru() -> &'static Locale {
        locale(Lang::Ru)
    }

    #[test]
    fn archive_selection_by_platform() {
        assert!(archive_for("windows", "x86_64").is_some());
        assert!(archive_for("linux", "x86_64").is_some());
        assert!(archive_for("linux", "aarch64").is_some());
        assert!(archive_for("macos", "aarch64").is_some());
        // An unknown platform — no auto-download.
        assert!(archive_for("plan9", "x86_64").is_none());
        assert!(archive_for("windows", "riscv64").is_none());
    }

    #[test]
    fn hex_encoding_is_lowercase() {
        assert_eq!(hex_lower(&[0x00, 0x0f, 0xff, 0xa5]), "000fffa5");
    }

    #[test]
    fn verify_sha256_matches_case_insensitively() {
        let digest = Sha256::digest(b"hello");
        let hex = hex_lower(&digest);
        assert!(verify_sha256(&digest, &hex, "u", ru()).is_ok());
        assert!(verify_sha256(&digest, &hex.to_uppercase(), "u", ru()).is_ok());
        assert!(verify_sha256(&digest, "deadbeef", "u", ru()).is_err());
    }

    #[test]
    fn sha_mismatch_error_is_localized() {
        // A regression against a forgotten `loc`: an en message with no Cyrillic, ru — Russian.
        let digest = Sha256::digest(b"hello");
        let en = verify_sha256(&digest, "deadbeef", "u", locale(Lang::En))
            .unwrap_err()
            .to_string();
        assert!(en.contains("sha256 mismatch"), "{en}");
        assert!(!en.chars().any(|c| ('а'..='я').contains(&c)), "{en}");
        let r = verify_sha256(&digest, "deadbeef", "u", ru())
            .unwrap_err()
            .to_string();
        assert!(r.contains("не совпал"), "{r}");
    }

    #[test]
    fn lockfile_covers_the_starter_set() {
        let dirs: Vec<&str> = wheels().map(|w| w.dir).collect();
        // Package directories, not distribution names: beautifulsoup4 lands as `bs4`,
        // pyyaml as `yaml`, pillow as `PIL`, fonttools as `fontTools`.
        let expected = "numpy pandas dateutil pytz requests urllib3 certifi idna bs4 soupsieve \
                        typing_extensions.py lxml sympy mpmath networkx tabulate openpyxl \
                        et_xmlfile pypdf yaml regex feedparser feedparser_sgmllib PIL matplotlib \
                        contourpy kiwisolver cycler fontTools packaging pyparsing";
        for dir in expected.split_whitespace() {
            assert!(dirs.contains(&dir), "missing wheel {dir}");
        }
    }

    /// Every non-comment row of the lock parses — [`wheels`] skips one that does not,
    /// so without this a typo would silently drop a package — and names an https wheel
    /// URL, a 64-character lowercase sha256 and a directory no other row claims.
    #[test]
    fn every_lock_row_parses() {
        let rows = WHEEL_LOCK
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
            .count();
        let parsed: Vec<Wheel> = wheels().collect();
        assert_eq!(parsed.len(), rows, "a lock row did not parse");
        let mut dirs = std::collections::HashSet::new();
        for w in &parsed {
            assert!(
                w.url.starts_with("https://") && w.url.ends_with(".whl"),
                "{}",
                w.url
            );
            let hex = w.sha256.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f'));
            assert!(w.sha256.len() == 64 && hex, "{}: {}", w.dir, w.sha256);
            assert!(dirs.insert(w.dir), "{} is claimed twice", w.dir);
        }
    }

    /// The version in a row's URL is what decides whether an installed package is
    /// replaced, so every row has to yield one.
    #[test]
    fn every_lock_row_names_its_release() {
        for w in wheels() {
            let (name, version) = w.release().rsplit_once('-').expect(w.url);
            assert!(!name.is_empty(), "{}", w.url);
            assert!(
                version.starts_with(|c: char| c.is_ascii_digit()),
                "{}",
                w.url
            );
        }
        let dateutil = wheels().find(|w| w.dir == "dateutil").unwrap();
        assert_eq!(dateutil.release(), "python_dateutil-2.9.0.post0");
    }

    /// A lock row for a made-up package: the main directory is `mypkg`, the distribution
    /// `My.Pkg` — the two names differ in the real lock as well.
    fn my_pkg(url: &'static str) -> Wheel {
        Wheel {
            dir: "mypkg",
            url,
            sha256: "",
        }
    }

    /// Unpacks a crafted wheel holding `files`, with a `RECORD` listing them, last.
    fn install(site: &Path, release: &str, files: &[&str]) {
        use std::io::Write as _;
        let record = format!("{release}.dist-info/RECORD");
        let mut listing: String = files.iter().map(|f| format!("{f},sha256=x,1\n")).collect();
        listing.push_str(&format!("{record},,\n"));
        let mut buf = Vec::new();
        let mut w = zip::ZipWriter::new(Cursor::new(&mut buf));
        let opts = zip::write::SimpleFileOptions::default();
        for f in files {
            w.start_file(*f, opts).unwrap();
            w.write_all(release.as_bytes()).unwrap();
        }
        w.start_file(record, opts).unwrap();
        w.write_all(listing.as_bytes()).unwrap();
        w.finish().unwrap();
        unpack_wheel(&buf, site, ru()).unwrap();
    }

    /// Every file under `site`, relative and `/`-separated, sorted.
    fn listing(site: &Path) -> Vec<String> {
        fn walk(site: &Path, dir: &Path, out: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    out.push(rel(site, &path) + "/");
                    walk(site, &path, out);
                } else {
                    out.push(rel(site, &path));
                }
            }
        }
        fn rel(site: &Path, path: &Path) -> String {
            let rel = path.strip_prefix(site).unwrap();
            rel.to_string_lossy().replace('\\', "/")
        }
        let mut out = Vec::new();
        walk(site, site, &mut out);
        out.sort();
        out
    }

    /// The defect: an installed package counted as present whatever its version was.
    #[test]
    fn a_package_is_installed_only_at_the_locks_version_and_whole() {
        let dir = tempfile::tempdir().unwrap();
        let site = dir.path();
        let old = my_pkg("https://x/My.Pkg-1.0-py3-none-any.whl");
        let new = my_pkg("https://x/my_pkg-2.0-py3-none-any.whl");
        assert!(!old.is_installed(site), "nothing is unpacked yet");
        install(site, "My.Pkg-1.0", &["mypkg/__init__.py"]);
        assert!(old.is_installed(site));
        assert!(!new.is_installed(site), "1.0 passed for 2.0");
        // An unpacking cut short: the files are there, the last one is not.
        std::fs::remove_file(site.join("My.Pkg-1.0.dist-info/RECORD")).unwrap();
        assert!(
            !old.is_installed(site),
            "half a package passed for a whole one"
        );
    }

    /// Replacing a version leaves exactly the new one: the module it dropped, the file and
    /// the package beside the main directory, the compiled bytecode and the old
    /// `.dist-info` are gone — and another package is untouched, a directory both write to
    /// and a name that only starts the same included.
    #[test]
    fn replacing_a_package_leaves_only_the_new_version() {
        let dir = tempfile::tempdir().unwrap();
        let site = dir.path();
        install(
            site,
            "My.Pkg-1.0",
            &[
                "mypkg/__init__.py",
                "mypkg/dropped.py",
                "mypkg_extra.py",
                "shared/mine/a.py",
            ],
        );
        for cached in [
            "mypkg/__pycache__/dropped.pyc",
            "shared/mine/__pycache__/a.pyc",
        ] {
            let path = site.join(cached);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, "bytecode").unwrap();
        }
        install(
            site,
            "my_pkg_tools-1.0",
            &["mypkg_tools/__init__.py", "shared/theirs.py"],
        );

        let new = my_pkg("https://x/my_pkg-2.0-py3-none-any.whl");
        remove_installed(site, &new).unwrap();
        install(site, "my_pkg-2.0", &["mypkg/__init__.py"]);

        assert!(new.is_installed(site));
        assert_eq!(
            listing(site),
            [
                "my_pkg-2.0.dist-info/",
                "my_pkg-2.0.dist-info/RECORD",
                "my_pkg_tools-1.0.dist-info/",
                "my_pkg_tools-1.0.dist-info/RECORD",
                "mypkg/",
                "mypkg/__init__.py",
                "mypkg_tools/",
                "mypkg_tools/__init__.py",
                "shared/",
                "shared/theirs.py",
            ]
        );
    }

    /// What an interrupted unpacking left has no `RECORD` to go by; the package's own
    /// directory still goes, a module of the version that never finished with it.
    #[test]
    fn replacing_a_half_unpacked_package_clears_its_directory() {
        let dir = tempfile::tempdir().unwrap();
        let site = dir.path();
        std::fs::create_dir_all(site.join("mypkg")).unwrap();
        std::fs::write(site.join("mypkg/stale.py"), "x").unwrap();
        remove_installed(site, &my_pkg("https://x/my_pkg-2.0-py3-none-any.whl")).unwrap();
        assert!(listing(site).is_empty(), "{:?}", listing(site));
    }

    #[test]
    fn a_record_line_never_names_a_path_outside_site_packages() {
        let path = |line| recorded_path(line).map(|p| p.to_str().unwrap());
        assert_eq!(path("a/b.py,sha256=x,1"), Some("a/b.py"));
        assert_eq!(path("a.dist-info/RECORD,,"), Some("a.dist-info/RECORD"));
        assert_eq!(path("\"a,b.py\",sha256=x,1"), Some("a,b.py"));
        for line in [
            "../x.py,,",
            "/etc/passwd,,",
            "a/../../x,,",
            ",,",
            "",
            "nothing",
        ] {
            assert_eq!(path(line), None, "{line:?}");
        }
    }

    /// The manifest `wasmer package unpack --format package` wrote for the pinned
    /// `python.webc` (3.13.20), cut to one `/nix/store` volume of four and one command of
    /// four, otherwise verbatim.
    const UNPACKED_PYTHON_MANIFEST: &str = r#"[package]
license = "Python-2.0"
entrypoint = "python3.13"

[dependencies]
"wasmer/bash" = "*"

[fs]
"/etc/ssl" = "./fs/etc/ssl"
"/nix/store/vlgjd2179ahfh509p1aid8fl22bw8ri3-tzdata-2026c" = "./fs/nix/store/vlgjd2179ahfh509p1aid8fl22bw8ri3-tzdata-2026c"

[[module]]
name = "python"
source = "./modules/python"

[[command]]
name = "python3.13"
module = "python"
runner = "https://webc.org/runner/wasi"

[command.annotations.wasi]
atom = "python"
env = ["PYTHONEXECUTABLE=/bin/python3.13", "SSL_CERT_DIR=/etc/ssl/certs", "SSL_CERT_FILE=/etc/ssl/certs/ca-bundle.crt"]
"#;

    #[test]
    fn the_image_manifest_adds_site_packages_and_a_name() {
        let out =
            with_site_packages(UNPACKED_PYTHON_MANIFEST).expect("the pinned manifest has [fs]");
        // The volume joins CPython's own inside the `[fs]` table, not after it.
        let fs_table: Vec<&str> = out
            .split("[fs]\n")
            .nth(1)
            .unwrap()
            .lines()
            .take_while(|l| !l.is_empty())
            .collect();
        assert!(
            fs_table.contains(&"\"/sp\" = \"../site-packages\""),
            "{out}"
        );
        assert!(
            fs_table.contains(&"\"/etc/ssl\" = \"./fs/etc/ssl\""),
            "{out}"
        );
        // `[package]` gains a name; `[[module]]` and `[[command]]` keep their own.
        assert!(package_is_named(&out), "{out}");
        assert_eq!(out.matches("name = ").count(), 3, "{out}");
        assert!(out.contains("entrypoint = \"python3.13\""), "{out}");
    }

    /// The image resolves nothing at launch: a dependency left in the manifest queries the
    /// registry on every start, and offline the sandbox does not start at all. The table
    /// goes, its neighbours stay, wherever in the file it stands.
    #[test]
    fn the_image_manifest_drops_the_packages_dependencies() {
        let out = with_site_packages(UNPACKED_PYTHON_MANIFEST).unwrap();
        assert!(!out.contains("dependencies"), "{out}");
        assert!(!out.contains("wasmer/bash"), "{out}");
        assert!(out.contains("license = \"Python-2.0\""), "{out}");

        let last = "[package]\nname = \"x/y\"\n\n[fs]\n\"/lib\" = \"./lib\"\n\n\
                    [dependencies]\n\"a/b\" = \"1\"\n\"c/d\" = \"2\"\n";
        let out = with_site_packages(last).unwrap();
        assert!(!out.contains("a/b") && !out.contains("c/d"), "{out}");
        assert!(out.contains("\"/lib\" = \"./lib\""), "{out}");
    }

    #[test]
    fn the_image_manifest_keeps_a_name_and_refuses_a_manifest_without_fs() {
        let named = "[package]\nname = \"x/y\"\nversion = \"1\"\n\n[fs]\n\"/lib\" = \"./lib\"\n";
        let out = with_site_packages(named).unwrap();
        assert_eq!(out.matches("name = ").count(), 1, "a second name: {out}");
        assert!(with_site_packages("[package]\nentrypoint = \"python\"\n").is_none());
    }

    #[test]
    fn unpack_wheel_extracts_into_site_packages() {
        // A crafted zip as a "wheel": a package file + dist-info.
        let mut buf = Vec::new();
        {
            let mut w = zip::ZipWriter::new(Cursor::new(&mut buf));
            let opts = zip::write::SimpleFileOptions::default();
            use std::io::Write as _;
            w.start_file("mypkg/__init__.py", opts).unwrap();
            w.write_all(b"x = 1\n").unwrap();
            w.start_file("mypkg-1.0.dist-info/METADATA", opts).unwrap();
            w.write_all(b"Name: mypkg\n").unwrap();
            w.finish().unwrap();
        }
        let dir = tempfile::tempdir().unwrap();
        unpack_wheel(&buf, dir.path(), ru()).unwrap();
        assert!(dir.path().join("mypkg/__init__.py").is_file());
        assert!(dir.path().join("mypkg-1.0.dist-info/METADATA").is_file());
    }

    #[test]
    fn extract_targz_roundtrip() {
        // Build a small tar.gz with a bin/wasmer file and unpack it.
        let mut gz = Vec::new();
        {
            let enc = flate2::write::GzEncoder::new(&mut gz, flate2::Compression::default());
            let mut tb = tar::Builder::new(enc);
            let data = b"#!fake wasmer\n";
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            // Owner and group only: the fixture just needs an executable entry,
            // the mode is never read back, and a world-executable bit in a test
            // is still a `rust:S2612` finding.
            header.set_mode(0o750);
            header.set_cksum();
            tb.append_data(&mut header, "bin/wasmer", &data[..])
                .unwrap();
            tb.into_inner().unwrap().finish().unwrap();
        }
        let archive = tempfile::tempdir().unwrap();
        let apath = archive.path().join("a.tar.gz");
        std::fs::write(&apath, &gz).unwrap();
        let dest = tempfile::tempdir().unwrap();
        extract_targz(&apath, dest.path(), ru()).unwrap();
        assert!(dest.path().join("bin/wasmer").is_file());
    }

    /// The one asset no lock-list row can cover reads its digest from a hand-copied
    /// constant, so the shape of that constant is worth a test: a truncated or
    /// upper-cased paste would only be discovered by a user whose `sandbox setup`
    /// suddenly refuses a perfectly good download.
    #[test]
    fn the_python_package_digest_is_a_well_formed_sha256() {
        assert_eq!(PYTHON_PACKAGE_SHA256.len(), 64);
        assert!(
            PYTHON_PACKAGE_SHA256
                .chars()
                .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)),
            "expected 64 lowercase hex characters, got `{PYTHON_PACKAGE_SHA256}`"
        );
    }

    #[tokio::test]
    async fn a_file_is_verified_against_its_own_digest() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("payload.bin");
        // Larger than the 64 KB read buffer, so the streaming loop runs more than once.
        let body: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
        std::fs::write(&path, &body).unwrap();
        let digest = hex_lower(&Sha256::digest(&body));

        verify_file_sha256(&path, &digest, "payload", ru())
            .await
            .expect("the digest of the bytes just written must match");

        let err = verify_file_sha256(&path, &"0".repeat(64), "payload", ru())
            .await
            .expect_err("a wrong digest must be refused");
        assert!(err.to_string().contains("payload"), "got: {err}");
    }

    /// The digest above is only useful if the registry still serves the build it
    /// names — a pin that has drifted turns every fresh `sandbox setup` into a
    /// refusal, which is a worse failure than the one it guards against. So this
    /// downloads `python.webc` for real, into an empty directory, and verifies it.
    ///
    /// Needs a `wasmer` binary, which it borrows from a sandbox this machine has
    /// already provisioned (`MINDFORK_SANDBOX_DIR`, else `target/debug/data/sandbox`);
    /// it never touches that directory's own `python.webc`. Run it when bumping
    /// [`PYTHON_PACKAGE`], together with `runs_real_python_in_sandbox`.
    #[tokio::test]
    #[ignore = "downloads ~60 MB from the Wasmer registry"]
    async fn live_the_registry_still_serves_the_pinned_python_build() {
        let host = std::env::var("MINDFORK_SANDBOX_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("target/debug/data/sandbox"));
        let Some(wasmer) = locate_wasmer(&host) else {
            eprintln!("skip: no wasmer under {}", host.display());
            return;
        };
        let fresh = tempfile::tempdir().unwrap();
        ensure_python_webc(
            fresh.path(),
            &wasmer,
            &SetupOptions { force: false },
            ru(),
            &mut |m: &str| eprintln!("{m}"),
        )
        .await
        .expect("a fresh download must match PYTHON_PACKAGE_SHA256");
    }

    #[tokio::test]
    async fn verifying_a_missing_file_names_it() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("absent.bin");
        let err = verify_file_sha256(&path, &"0".repeat(64), "absent", ru())
            .await
            .expect_err("a missing file cannot verify");
        assert!(err.to_string().contains("absent.bin"), "got: {err:#}");
    }

    /// A step that does not finish is stopped at its limit, not waited on. The three
    /// `wasmer` calls had no limit, so a registry that accepted the connection and stalled
    /// hung `sandbox setup` for ever. A real command that outlives the limit, on either
    /// platform.
    #[tokio::test]
    async fn a_step_that_does_not_finish_is_stopped_at_its_limit() {
        let cmd = if cfg!(windows) {
            let mut c = tokio::process::Command::new("ping");
            c.args(["-n", "30", "127.0.0.1"]);
            c
        } else {
            let mut c = tokio::process::Command::new("sleep");
            c.arg("30");
            c
        };
        let started = std::time::Instant::now();
        let out = bounded_output(cmd, Duration::from_millis(300)).await;
        assert!(
            out.is_none(),
            "past its limit the step is reported as stopped"
        );
        assert!(
            started.elapsed() < Duration::from_secs(10),
            "and not waited on: {:?}",
            started.elapsed()
        );
    }

    /// And a stopped `wasmer` step fails with the step's name and its limit. Unix only,
    /// like the stub below: a script the shell executes is the cheap way to a `wasmer`
    /// that hangs.
    #[cfg(unix)]
    #[tokio::test]
    async fn a_wasmer_step_that_hangs_fails_naming_the_step_and_its_limit() {
        use crate::shared::i18n::{Lang, locale};
        use std::io::Write;
        use std::os::unix::fs::PermissionsExt;

        let dir = tempfile::tempdir().unwrap();
        let wasmer = dir.path().join("wasmer");
        let mut f = std::fs::File::create(&wasmer).unwrap();
        writeln!(f, "#!/bin/sh").unwrap();
        writeln!(f, "exec sleep 30").unwrap();
        drop(f);
        std::fs::set_permissions(&wasmer, std::fs::Permissions::from_mode(0o755)).unwrap();

        let args: [&std::ffi::OsStr; 2] = ["package".as_ref(), "build".as_ref()];
        let err = wasmer_command(&wasmer, &args, Duration::from_secs(1), locale(Lang::En))
            .await
            .expect_err("a step that hangs fails");
        let msg = err.to_string();
        assert!(
            msg.contains("package build") && msg.contains("1 s"),
            "{msg}"
        );
    }

    /// A `wasmer` that does just enough for [`pack_image`]: `package unpack` lays down a
    /// manifest with the `[fs]` table the rewrite needs, `package build` writes the file it
    /// was pointed at. Unix only — CI runs it, and a stub the shell can execute is the
    /// cheap half of this; what it pins is the **order**, which is platform-independent.
    #[cfg(unix)]
    fn stub_wasmer(at: &Path) -> PathBuf {
        use std::io::Write;
        use std::os::unix::fs::PermissionsExt;

        let script = at.join("wasmer");
        let mut f = std::fs::File::create(&script).unwrap();
        writeln!(f, "#!/bin/sh").unwrap();
        writeln!(f, "case \"$2\" in").unwrap();
        // args: package unpack --format package --out-dir <staging> <python.webc>
        writeln!(f, "  unpack) mkdir -p \"$6\";").unwrap();
        writeln!(
            f,
            "    printf '[package]\\nname = \"a/b\"\\nversion = \"1.0.0\"\\n\\n[fs]\\n' > \"$6/wasmer.toml\" ;;"
        )
        .unwrap();
        // args: package build <staging> -o <partial>
        writeln!(f, "  build) printf 'FRESHLY-PACKED' > \"$5\" ;;").unwrap();
        writeln!(f, "esac").unwrap();
        drop(f);
        std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();
        script
    }

    /// The defect this order exists for: packing used to rename the new image over the
    /// installed one and only *then* start it, so a candidate that did not run destroyed
    /// the sandbox that did — and `plan` reports ready on a file that merely exists, so
    /// every call in every chat failed at launch with the tool still advertising itself.
    ///
    /// Packing must therefore leave the installed image untouched; installing it is a
    /// separate step, after the start.
    #[cfg(unix)]
    #[tokio::test]
    async fn packing_leaves_the_installed_image_alone_and_installing_replaces_it() {
        use crate::shared::i18n::{Lang, locale};
        use crate::shared::sandbox::SANDBOX_IMAGE;

        const WORKING: &[u8] = b"the sandbox that works today";
        let dir = tempfile::tempdir().unwrap();
        let at = dir.path();
        std::fs::write(at.join(SANDBOX_IMAGE), WORKING).unwrap();
        std::fs::write(at.join("python.webc"), b"webc").unwrap();
        let wasmer = stub_wasmer(at);
        let loc = locale(Lang::En);

        pack_image(at, &wasmer, loc, &mut |_| {}).await.unwrap();
        assert_eq!(
            std::fs::read(at.join(SANDBOX_IMAGE)).unwrap(),
            WORKING,
            "packing must not touch the image the runtime is using"
        );
        assert_eq!(
            std::fs::read(at.join(partial_image())).unwrap(),
            b"FRESHLY-PACKED",
            "the candidate is what packing produces"
        );

        install_image(at, loc, &mut |_| {}).await.unwrap();
        assert_eq!(
            std::fs::read(at.join(SANDBOX_IMAGE)).unwrap(),
            b"FRESHLY-PACKED",
            "installing is the step that replaces it"
        );
        assert!(
            !at.join(partial_image()).exists(),
            "the candidate is consumed by the install, not left beside it"
        );
    }

    /// With a real `wasmer`: a candidate that cannot start fails `setup`, the installed
    /// image is **byte for byte** the one that was there, and the rejected candidate is not
    /// left behind. `#[ignore]` — needs the binary a provisioned sandbox holds.
    #[tokio::test]
    #[ignore = "requires a real wasmer binary (MINDFORK_SANDBOX_WASMER)"]
    async fn a_candidate_that_does_not_start_leaves_the_installed_image_alone_live() {
        use crate::shared::i18n::{Lang, locale};
        use crate::shared::sandbox::SANDBOX_IMAGE;

        if std::env::var_os("MINDFORK_SANDBOX_WASMER").is_none() {
            eprintln!("skip: MINDFORK_SANDBOX_WASMER not set");
            return;
        }
        const WORKING: &[u8] = b"the sandbox that works today";
        let dir = tempfile::tempdir().unwrap();
        let at = dir.path();
        std::fs::write(at.join(SANDBOX_IMAGE), WORKING).unwrap();
        std::fs::write(at.join(partial_image()), b"not a webc at all").unwrap();

        let err = verify_image(at, locale(Lang::En), &mut |_| {})
            .await
            .expect_err("junk must not pass verification");
        eprintln!("verification said: {err}");
        assert_eq!(
            std::fs::read(at.join(SANDBOX_IMAGE)).unwrap(),
            WORKING,
            "a failed verification must not cost the user the sandbox they had"
        );
        assert!(
            !at.join(partial_image()).exists(),
            "the rejected candidate is cleaned up, not left as dead weight"
        );
    }
}
