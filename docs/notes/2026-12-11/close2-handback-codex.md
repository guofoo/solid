**Can this be merged?** Yes, after independent review on the v0.34.2 platform. The initial build against Makepad `57c69fb07` failed in the unchanged kernel adapter. Verification used `15cf31c3a`.

`close2` fast-forwarded to `0e293be1`. Code and cells are `7f9693ae`, changelog `89f453d0`. The worktree is clean. The check reuses the solved trial. My first swing expectations failed because an exact close trades a length. I corrected those new cells. No older cell expectation or tagged entry changed.

**AK-3 on `89f453d0`** passed all three hidden replays. All three apps exited. Both 30 mm cues showed 42.135 mm vertical and a 0.003 mm move. Both receipts said Line 4’s 30 mm followed from the close. Return repeated the move. Both files were identical, saving (80,−30) (115,−30) (115,12.135) (110,12.135) (80,12.135).

The 2 mm cue showed 42 mm vertical. Cue and Return reported 0.001 mm. Line 3’s 8 mm followed. Saved corners were (109,−30) (119,−30) (119,12) (111,12) (109,12).

**Rule-outs on private copies of `89f453d0`** confirmed the commit check was needed in 26 cells. Removing it failed 12 old-cue replays, eight earlier-Alt cases, four origin ties and two rounded-triangle trades. Reverting cue order alone failed 12 swing cells. The cue can still predict vertical when the receipt says “was not squared”.

**Release runs on `89f453d0`** passed 1,083 app tests, 34 demos, three `opens_as_main` and seven `sketch_file_roundtrip`. No failures. Four ignored app checks and the separate volume gate were not run.
