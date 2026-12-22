Sat Dec 19 19:27:44 PST 2026 | start: read AGENTS.md, approximation.rs, exact_profiles.rs, volumes.rs, named_files.rs, display_worker.rs, mesh_engine.rs, work_time.rs, review reports
Sat Dec 19 19:34:22 2026 | built exact_profiles release binary; starting 5x plain + 5x bg replay
Sat Dec 19 19:49:08 2026 | exact_profiles replay done; scanning crates/model/tests and crates/engine/tests
Sat Dec 19 19:53:11 2026 | building 56 class test binaries (36 solid-model, 20 solid-engine)
Sat Dec 19 19:54:30 2026 | built 56 binaries; starting plain + bg runs of all 56 binaries
Sun Dec 20 09:11:51 2026 | resumed (load { 12.99 12.42 11.78 }): upgrading table columns and continuing binaries 21..56 from solid-model/patterns on tree eed3b512
Sun Dec 20 10:32:27 2026 | completed binaries 21..56 on eed3b512 (0 red in 21..56); running plain-alone reruns of 4 differing exact_profiles tests
Sun Dec 20 10:35:43 2026 | fast-forwarded to main e8fd753f; building and running 13 changed/new class binaries
Sun Dec 20 10:56:26 2026 | stage 2: added support/display_final.rs and repaired exact_profiles, round_part_dimensions, named_files; running 5x bg verification
Sun Dec 20 11:28:40 2026 | stage 2: 5/5 bg PASS on all 3 binaries, committed c44435c2 + c239a249; running take-out on exact_profiles
Sun Dec 20 11:29:49 2026 | take-out confirmed (4/9 FAILED at bg, restored clean); starting solid-model whole crate (--no-fail-fast)
Sun Dec 20 12:46:45 2026 | solid-model whole crate PASS (109 targets, 969 passed, 0 failed, 4 ignored); report.md written; done
