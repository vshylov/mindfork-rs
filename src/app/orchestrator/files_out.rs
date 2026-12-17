//! A chat's file on its way to the person: shown in the feed (`/file view`) and written to
//! disk (`/file save`) — docs/research/file-view-and-story-text.md §3.1–§3.2, spec §9.7.
//!
//! What a handle means is decided on the loop, against the chat's one numbered list; the
//! disk is touched off it, and the outcome comes back through the channel `/file open`
//! uses ([`OpenResult`]), addressed to the chat it was asked in.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use uuid::Uuid;

use super::Orchestrator;
use super::attachments::OpenResult;
use super::chats::display_path;
use crate::entities::attachment::{Resolved, format_bytes};
use crate::features::chat_files;
use crate::features::chat_inputs::{self, ChatInput};
use crate::features::file_command::FileProgress;
use crate::features::file_view::{FileView, ViewKind, split_save};
use crate::shared::i18n::Locale;
use crate::shared::paths::typed_path;

/// Where the bytes of something to write are.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Source {
    /// The chat's own copy of a file, read when it is written out.
    Copy(PathBuf),
    /// A text the chat holds.
    Text(String),
    /// A picture of a message, base64 as the chat holds it.
    Picture(String),
}

/// One write to disk, decided and not yet made.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct WriteOut {
    /// What is written, as the note names it.
    pub(super) name: String,
    /// The file name it gets where the path does not give one.
    pub(super) file_name: String,
    pub(super) source: Source,
    /// The path as typed.
    pub(super) path: Option<String>,
    /// What the note adds ([`FileProgress::Written`]).
    pub(super) detail: Option<String>,
}

impl WriteOut {
    /// Where the bytes go: the path as typed, under the file's own name when that is a
    /// folder or nothing was typed. A relative path is the folder's the application was
    /// started in, as for `/export`.
    fn destination(&self) -> PathBuf {
        let Some(path) = &self.path else {
            return PathBuf::from(&self.file_name);
        };
        let to = typed_path(path);
        if path.ends_with(std::path::is_separator) || to.is_dir() {
            to.join(&self.file_name)
        } else {
            to
        }
    }

    /// Writes it, never over an existing file. Blocking.
    pub(super) fn run(self, loc: &'static Locale) -> FileProgress {
        let to = self.destination();
        match self.write(&to) {
            Ok(()) => FileProgress::Written {
                path: display_path(&to),
                name: self.name,
                detail: self.detail,
            },
            Err(err) => FileProgress::Failed(refusal(&self.name, &to, &err, loc)),
        }
    }

    fn write(&self, to: &Path) -> Result<(), WriteError> {
        match &self.source {
            Source::Copy(from) => {
                let bytes = std::fs::read(from).map_err(WriteError::Gone)?;
                chat_files::write_new(to, &bytes)?;
                // The mark of a download goes with the copy, as with every copy this
                // application makes (docs/lessons.md §6).
                chat_files::mark(to, crate::shared::os_open::zone_of(from).as_deref());
            }
            Source::Text(text) => chat_files::write_new(to, text.as_bytes())?,
            Source::Picture(data) => {
                use base64::Engine as _;
                let bytes = base64::engine::general_purpose::STANDARD
                    .decode(data)
                    .map_err(|e| WriteError::Gone(std::io::Error::other(e)))?;
                chat_files::write_new(to, &bytes)?;
            }
        }
        Ok(())
    }
}

/// Why nothing was written.
enum WriteError {
    /// What was to be written cannot be read.
    Gone(std::io::Error),
    /// The place it was to go to does not take it.
    Refused(std::io::Error),
}

impl From<std::io::Error> for WriteError {
    fn from(err: std::io::Error) -> Self {
        Self::Refused(err)
    }
}

fn refusal(name: &str, to: &Path, err: &WriteError, loc: &'static Locale) -> String {
    let err = match err {
        WriteError::Gone(err) => {
            return loc.tf(
                "ui.err.file_copy_unreadable",
                &[("name", name), ("err", &err.to_string())],
            );
        }
        WriteError::Refused(err) => err,
    };
    let path = display_path(to);
    match err.kind() {
        ErrorKind::AlreadyExists => loc.tf("ui.err.file_save_exists", &[("path", &path)]),
        ErrorKind::NotFound => loc.tf("ui.err.file_save_no_folder", &[("path", &path)]),
        _ => loc.tf(
            "ui.err.file_save_failed",
            &[("path", &path), ("err", &err.to_string())],
        ),
    }
}

/// What a view finds where a file is: its text, or why there is none to show. Blocking.
fn view_copy(
    item: &ChatInput,
    from: &Path,
    hint: Option<&str>,
    loc: &'static Locale,
) -> FileProgress {
    match crate::features::rag_ingest::read_text(from, hint) {
        Ok(file) => FileProgress::Viewed(view_of(item, &file.text, ViewKind::of_name(&item.name))),
        Err(err) if err.kind() == ErrorKind::InvalidData => {
            FileProgress::Failed(not_text(item, loc))
        }
        Err(err) => FileProgress::Failed(loc.tf(
            "ui.err.file_copy_unreadable",
            &[("name", &item.name), ("err", &err.to_string())],
        )),
    }
}

fn view_of(item: &ChatInput, text: &str, kind: ViewKind) -> FileView {
    FileView::new(
        item.source.clone(),
        item.name.clone(),
        format_bytes(item.bytes as usize),
        text,
        kind,
        format!("/file save #{}", item.handle),
    )
}

fn not_text(item: &ChatInput, loc: &'static Locale) -> String {
    let handle = item.handle.to_string();
    loc.tf(
        "ui.err.file_not_text",
        &[("name", &item.name), ("handle", &handle)],
    )
}

impl Orchestrator {
    /// Shows the text of one of the chat's files in the feed (`/file view <name|#N>`). An
    /// attachment's is the snapshot the model reads; a stored file's is read off the loop.
    pub(super) fn handle_file_view(&mut self, target: String) {
        let Some(chat_id) = self.active_id else {
            self.fail_file(self.ui_locale().t("ui.err.file_no_active_chat"));
            return;
        };
        let (items, dir) = self.chat_file_list(chat_id);
        let Some(item) = self.resolve_file_handle(&items, &target) else {
            return;
        };
        let loc = self.ui_locale();
        let attached = item.attachment.and_then(|at| {
            let chat = self.chats.iter().find(|c| c.id == chat_id)?;
            chat.attachments.get(at)
        });
        if let Some(attachment) = attached {
            // A document that kept its original: what is shown is the text read out of
            // it, and its name's extension says nothing of that text.
            let kind = match attachment.file_id {
                Some(_) => ViewKind::Plain,
                None => ViewKind::of_name(&attachment.name),
            };
            let view = view_of(&item, &attachment.text, kind);
            self.emit_file_progress(FileProgress::Viewed(view));
            return;
        }
        let copy = item.file.as_deref();
        let Some(from) = copy.and_then(|name| chat_files::confined(&dir, name).ok()) else {
            self.fail_file(&not_text(&item, loc));
            return;
        };
        let hint = crate::shared::text_decode::tld_hint(self.config.interface.language);
        self.off_the_loop(chat_id, move || view_copy(&item, &from, hint, loc));
    }

    /// Writes one of the chat's files to disk (`/file save <name|#N> [path]`).
    pub(super) fn handle_file_save(&mut self, line: &str) {
        let Some(out) = self.plan_save(line) else {
            return;
        };
        if let Some(chat_id) = self.active_id {
            self.write_out(chat_id, out);
        }
    }

    /// What `/file save <line>` writes and where — or `None`, every refusal having been
    /// reported here.
    pub(super) fn plan_save(&self, line: &str) -> Option<WriteOut> {
        let Some(chat_id) = self.active_id else {
            self.fail_file(self.ui_locale().t("ui.err.file_no_active_chat"));
            return None;
        };
        let (items, dir) = self.chat_file_list(chat_id);
        let reaches = |target: &str| chat_inputs::resolve(&items, target) != Resolved::Nothing;
        let Some(said) = split_save(line, reaches) else {
            // Nothing in it is a file of this chat: refused in the words every `/file`
            // command refuses an unknown name in.
            self.resolve_file_handle(&items, line);
            return None;
        };
        let item = self.resolve_file_handle(&items, &said.target)?;
        let chat = self.chats.iter().find(|c| c.id == chat_id)?;
        let source = if let Some(name) = &item.file {
            match chat_files::confined(&dir, name) {
                Ok(path) => Source::Copy(path),
                Err(err) => {
                    let msg = self.ui_locale().tf(
                        "ui.err.file_copy_unreadable",
                        &[("name", &item.name), ("err", &err.to_string())],
                    );
                    self.fail_file(&msg);
                    return None;
                }
            }
        } else if let Some(at) = item.attachment {
            Source::Text(chat.attachments.get(at)?.text.clone())
        } else {
            let mut images = chat.messages.iter().flat_map(|m| m.images.iter());
            Source::Picture(images.nth(item.image?)?.data.clone())
        };
        Some(WriteOut {
            name: item.name,
            // The name the sandbox gets it under: one a file system takes, with the
            // extension of what the bytes are.
            file_name: item.staged,
            source,
            path: said.path,
            detail: None,
        })
    }

    /// Writes `out` off the loop and reports it.
    pub(super) fn write_out(&self, chat_id: Uuid, out: WriteOut) {
        let loc = self.ui_locale();
        self.off_the_loop(chat_id, move || out.run(loc));
    }

    pub(super) fn off_the_loop(
        &self,
        chat_id: Uuid,
        work: impl FnOnce() -> FileProgress + Send + 'static,
    ) {
        let tx = self.open_tx.clone();
        tokio::task::spawn_blocking(move || {
            let progress = work();
            let _ = tx.send(OpenResult { chat_id, progress });
        });
    }
}
