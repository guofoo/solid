# Review AS, fourth look: `smalls2` at `f7f8bcae` (Codex), 2026-12-13: clean by N-101

The reviewer's report, word for word, as it reached the architect at 18:47 (the look ran from
17:05). Its prompt: `review-as-smalls2-fourth-look-prompt.txt`. What followed: decision N-306
and a sixth, small round (`smalls2-round6-message.md`).

---

Clean by N-101

1. With `said=None`, health wording is unchanged. The previous selection rule still applies. Every remaining path retains a nonempty failure clause and the same punctuation.

2. At 900 and 2400, select failed Fillet 1 in s9-lostplus4, open Edges, remove the lit 4 mm piece, Return, re-add it, Return. Each receipt gives the failure and “Showing Mirror 1” once. Adding a second failing part also gives “Chamfer 1 failed” and “Showing Box 1” once each.

3. **Test and changelog mismatch.** Intersect Box 1 with Cylinder 1 displaced 1000 mm, then select its waiting Fillet and press Edges. The view is empty. At both widths the refusal ends “1 feature waits for Intersect 1” once. “Nothing of Part 1 is shown” appears without the Fillet. The test installs history but omits the Fillet from `failures`. Recording it privately reproduced the window and failed the changed expectation (1/1, 19s).

4. Restoring round 4’s health code privately failed 2/2 assertions (192s), missing “Showing Mirror 1” and “Every other feature of Part 1 is built”.

5. Both rename claims and all six limitations reproduced. The 300-word name remained editable and saved intact. Both builds showed only “Selected Box 2”. The diff affects only v0.34.5, including main’s separate Sketch on Face entry. v0.34.4 matches bytewise.

Head passed 94/94 (5850s), 52 Edges and 42 health including seven notices. Skipped whole suites, demos and volumes. Detached f7f8bcae clean. All 20 windows quit, pgrep verified. Nothing running.