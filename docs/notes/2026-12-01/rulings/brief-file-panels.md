# Brief: check the file dialogs and Quit on the real app

## The bigger picture

"Solid" is a SolidWorks-class 3D CAD application in Rust on the Makepad framework, built
MVP-style: small versions a person can actually use, each shown to stakeholders. Sixteen
versions and fix releases were tagged in two days, and every check so far drove the app through
Makepad's remote control on a hidden window. Four things have never been checked by anyone,
because they go through macOS itself: the **Open** button, **Save As** (and Save on a new
document), **Export STL**, each of which raises a native file panel, and **Quit** (Cmd-Q, the
application menu, closing the window) with unsaved changes. Stakeholders will press exactly
these in their first five minutes.

The owner says that the Makepad framework has APIs and capabilities, in its core or as part of
Makepad Studio, that let an agent make GUI presses beyond what we use today, and asked us to
try them for this. I am the architect; I have not found out what they are. You do, and then you
use them.

## Where things are

- You are in a git worktree on branch `dialogs`, cut from `main` (v0.10.6).
- Read first: `AGENTS.md` ("Checking the running app"), `README.md`, `CHANGELOG.md` (v0.10.4:
  the quit guard and what was left unverified), `demos/v0.9.sh` (how a scripted check looks).
- Our side: `app/src/main.rs` (`open_select_file_dialog`, `open_save_file_dialog`,
  `FileDialogAction`, the quit guard), `tools/remote` (our client for the remote control).
- The platform, read-only, at `../mp/makepad`. Places to start: `libs/remote` (the `ui` verbs
  find, act, type, wait, present, snap, speak, lint and **oscheck**; `mcp.rs`; the hub;
  `TUNNEL.md`), `platform/src/file_dialogs.rs`, `platform/src/hosted_relay.rs` (a hosted child
  relays its file pickers to a host, which may be something a test can stand in for),
  the studio protocol in `platform/src`, the macOS backend under `platform/src/os` (how a panel
  is raised, what `MAKEPAD_HIDE_WINDOWS` changes, how Cmd-Q and the menu arrive), `docs/`, the
  platform's own `AGENTS.md`, and any example or test that drives a dialog.

## What to do

1. **Find out what the platform offers.** List each capability, what it can and cannot do, and
   how it is used: in particular whether anything can (a) answer or drive a native file panel,
   (b) deliver Cmd-Q or the menu's Quit by the path a person's key press takes, rather than
   injected into the widget tree, (c) see what the OS is showing.
2. **Use it on a release build to check the four flows.** Copy `samples/bracket.solid` into
   DIR and work only there.
   - **Open**: press Open, choose the file, and the document opens (title, tree, status).
     Cancel: nothing changes and the status says so. Open with unsaved changes: the guard does
     what its code says.
   - **Save As**, and **Save** on a new document: a new name in DIR; the file is written; the
     title follows; starting the app again with that file gives the same document. Cancel. A
     name typed without the extension. A name that exists already.
   - **Export STL**: a name in DIR; the file is a valid STL and matches what
     `solid --export-stl` writes for the same document. Cancel.
   - **Quit**: Cmd-Q, the application menu's Quit and closing the window, each with and
     without unsaved changes. The guard does what the changelog says; nothing is lost
     silently; without changes the app simply quits.
3. **Fix what is broken on these paths**, root cause first, each with a test, small changes
   only. Describe anything larger instead of fixing it.
4. **Leave a repeatable check behind** if one is possible: a script in the style of the demo
   scripts. If it shows nothing on screen it can be `demos/dialogs.sh`. If it flashes a panel
   on the owner's screen, put it at `demos/manual/dialogs.sh`, so that
   `for d in demos/*.sh` does not pick it up, and say so at its top.
5. Commit your work on your branch.

## Extra rules for this task

- The owner may be using this machine while you work. A native panel may appear on their
  screen for a moment: that is accepted for this task only. Never leave a panel open: every
  panel you raise is answered or cancelled within seconds, and you check that it has gone
  before anything else.
- You may start one visible instance, briefly, where a flow can only be exercised with a
  visible window. Say when you did.
- In a panel, go only to DIR. Never choose, overwrite or delete a file outside DIR.
- macOS permissions: do not grant, request or change any (Accessibility, Automation, Screen
  Recording) and change no system setting. If the OS asks for one, do not answer for the
  owner: back out and report what was asked. Prefer the platform's own mechanisms. OS-level
  scripting (osascript, System Events) is the last resort, only where it needs no new
  permission, and reported as such.
- Every other button of the app is driven as the demo scripts do it.

## Report back (your final message, also written to `REPORT`)

Lead with the answer: which of the four flows are now verified, and how. Then: what the
platform offers (a short table); for each flow and each case: verified through the real panel,
verified through a substitute path (say exactly what was and was not exercised), or not
verified and why; every fault found, fixed or not; what you committed; what appeared on the
owner's screen; whether anything asked for a permission. Do not paste source.
