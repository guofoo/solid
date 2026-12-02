## Your findings: files and export

Rulings say what must be true, not how.

1. **Review finding 1 (data loss).** An export checks its destination, stages its bytes,
   and then replaces whatever is at that path, even if a valid document arrived there in
   between. Ordinary Save already checks the file its atomic exchange displaced. What must
   be true: an export, STL or STEP, from the window or the command line, never destroys a
   file it did not look at. If something else is at the destination when the bytes are
   published, that something survives and the export says so.
2. **Review finding 5 (a wrong file written).** The bytes are prepared, the system's file
   panel is open, a feature that was pending commits, the person chooses a destination, and
   the export reports success for a body list that is no longer the document. What must be
   true: what is written is the document as it is when it is written. If the document
   changed after the bytes were prepared, they are prepared again before anything is
   written, and the status says what was exported. The same for both formats, and for the
   Save family if it has the same shape.
3. **Review finding 13.** Save As onto a document that another running copy of Solid holds
   goes straight to replacement. What must be true: it warns as Open does, in the window,
   before anything is replaced, and offers to go on or not.
4. **Review finding 14.** If the lock registry in the temporary directory is broken (a
   file where the directory should be, no permission), a person cannot open a file or use
   Save As anywhere. What must be true: the lock is a courtesy. When it cannot be taken or
   read, Solid says once that it cannot tell whether the file is open elsewhere, and
   opening and saving go on. A person can never be shut out of saving their work.
5. **Review finding 15.** A Save through a symbolic link whose target does not exist yet
   leaves the lease under the link's own name, so a second copy opens the new target with
   no warning. What must be true: after any write, the lease is under the file's real
   identity.
6. **From the by-hand session.** When Save is refused because the file changed on disk, the
   only way on is Save As. What must be true: the person is offered, in the window, the
   three things an editor offers: write over it anyway, save under another name, or load
   what is on disk (which discards what is here, and so asks for a second press as New
   does). No system dialog.
7. The neighbours of all of these in `app/src/disk.rs`, `app/src/export.rs`, the Save,
   Save As, Open and export paths of `app/src/main.rs`, and the command line's exports:
   look for the same shapes (a check and a use with a gap between them; a path taken as
   the identity of a file; a failure of something optional that stops something required).

`demos/v0.19.sh` plays the open warning and `demos/manual/dialogs.sh` the panels with
substitute replies: extend them for 3 and 6. Never press Open, Save As or an Export button
on a real window in your checks: use the synthetic replies the tests already use.
