# Review DB of `propswrap1`, to finish: the runs still owed, one finding from the whole run, and the report (2026-12-22, decision N-659)

Review DB, to finish: your run ended on 2026-12-20 at 19:01 while you waited out a refused run, and no report was written. It is now 2026-12-22 and the machine is quiet.

Your last words were that items 1 to 6 are complete, that `mass_properties::` passed with 42 and `refresh::tests::bar_fit::` with 17, and that the count read 2 when you tried `tests::toolbar_wrap::`. Your worktree is as you left it.

## 1. The runs still owed

`tests::toolbar_wrap::` and every other filter of the guard list you had not run, each behind the count as before:

```sh
n=$(ps -Ao command | /usr/bin/grep -c 'target/release/build/solid/[0-9a-f]*/out/solid-[0-9a-f]'); if [ "$n" -le 1 ]; then <run>; else echo "refused: $n runs"; fi
```

A refusal is waited out in the foreground of your run. Do not end your turn while a run or a timer of yours is still going: that is how the first run ended without a report.

## 2. One more item: a Loft's fields move

A whole run of the batch on another machine failed one demo script: `demos/v0.14.sh`, at the step after "ok   fixed field positions on sweep". Its check is on the Loft's panel. The fields stand at y = 492, 524, 556, 636, 668, 700 and 732 while the panel says "checking exact geometry", and at 497, 529, 561, 641, 673, 705 and on once the body has settled. The demo holds that a panel's fields do not move when its body settles. On the batch without `propswrap1` the script passes.

- Replay it on your tree: `tools/gate/demos.sh demos/v0.14.sh`. It starts its own hidden windows and ends them.
- Show whether the repair does it: the same script on the tree before the repair, built as you built it for item 1.
- Say which readout grows on the Loft's panel, between which two texts, and by how many rows.
- The script stopped at the Loft, so nothing after it was checked. Find out what else moves: every panel the script visits after the Loft, and any panel whose readout is one row under the preview and two rows settled, or the other way.
- Say what an ordinary part's panel does between "checking exact geometry" and its settled figures on your tree and before the repair: the same places or not, to the pixel.

Windows as before: only hidden, with `--remote`, a file path and private data and lock folders; ended by the remote client's `quit`; never Open, Import, Save As or an Export button; the `solid` binary has no `--help`, and `solid --help`, `solid` alone or any unknown flag opens a real window on the owner's screen.

## 3. The report

Write `report.md` in your folder, and give the same text as your last message. Its first line is `Clean` or `Not clean`. A panel whose fields move when its body settles is a finding. Then: every item of the brief with what you saw (the windows, the widths, the put-backs with their panic lines, the longer texts, the ordinary part to the pixel, the short window, the banners), item 2 above, every run with its start from `date`, exit, counts and seconds, what you did not run, and `git status --short` of your worktree.
