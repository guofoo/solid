# dimvalue1, round 6, the follow-up: three lines of `main` restored (the Codex engineer's hand-back), 2026-12-16 (16:39)

The engineer's last message, kept as it came (head `e3686d76`, one commit on `7711df52`).

---

## Round 6 follow-up — restore Makepad capture checks

Committed `e3686d764ff0d328f6d7772253428e2c9c573674` on `dimvalue1`. All three lines match `main` exactly. `pointer_down()` is private to the refused mouse-move filter.

`app/src/main.rs:459`
```rust
            || matches!(event, Event::Actions(_)) && !cx.fingers.any_areas_captured() && self.s.accepts_commands()) {
```

`app/src/replies.rs:143,263`
```rust
        self.builds_waiting_for_release = cx.fingers.any_areas_captured() || !self.s.accepts_commands();
            || self.held_part_picks() || cx.fingers.any_areas_captured() || !self.s.accepts_commands()
```

**Guard.** `the_window_leaves_finger_state_to_makepad` permits only `cx.fingers.any_areas_captured()` and rejects other finger-state access, `CxFingers` and `process_touch_update_end`. Adding `let _copy = cx.fingers.clone();` in `ask_input.rs` failed the guard and named that file (`restore-clone.out`, line 47). I removed the clone before the final runs.

**Reply timing.** No table differed from its settled control beyond the expected note. No existing expectation changed. The new test released a real box rebuild while the refused button was down and the ask still awaited its answer. The independent display reply made the box current on the first take, before mouse-up in both orders. Both saved 42.059482 mm with identical file bytes. Other model replies still follow the existing solve hold.

Times came from `date +%s`. T means `cargo test --release --offline -p solid --`. Both thread limits were 4.

| Command | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| T a_refused_press_does_not_delay_a_display_reply tests::sources::the_window_leaves_finger_state_to_makepad --nocapture | 0 | 2 | 0 | 0 | 18 |
| T tests::sources::the_window_leaves_finger_state_to_makepad (clone added) | 101 | 0 | 1 | 0 | 10 |
| `cargo build --release --offline -p solid -p solid-remote-client` | 0 | — | — | — | 5 |
| T tests::seam:: tests::clocks:: tests::temp_places:: tests::sources:: tests::new_features:: tests::window:: tests::demo_lines:: | 0 | 39 | 0 | 0 | 97 |
| T dimensions:: dimension_edit:: fields:: sketch_ui:: sketch_tools:: edit_gate:: editor_entry:: deferred_input:: | 0 | 530 | 0 | 0 | 1537 |
| T replies:: visit:: worker_failures:: working_files:: | 0 | 79 | 0 | 0 | 1156 |
| `tools/gate/demos.sh` | 0 | 34 | 0 | 0 | 1478 |

The worktree is clean. `git diff --check 7711df52 HEAD` passed. Nothing of mine remains running.