# Run journal

Wall seconds from date. The three result columns total the test binaries that printed a result, demo verdicts, or private windows replayed and closed. A blank count means no Rust test result, including compile failures. Take-outs deliberately return 101. “checkguards” is a wrapper for the preceding three lines. A zero-second build completed in one clock second.

| Run | Exit | Passed | Failed | Ignored | Seconds |
|---|---:|---:|---:|---:|---:|
| [initialA](initialA.txt) | 101 | 17 | 1 | 0 | 38 |
| [tableA](tableA.txt) | 101 | 18 | 1 | 0 | 34 |
| [checkAB](checkAB.txt) | 101 | – | – | – | 3 |
| [checkAB2](checkAB2.txt) | 101 | 18 | 1 | 0 | 42 |
| [checkAB3](checkAB3.txt) | 0 | 1 | 0 | 0 | 26 |
| [firstB](firstB.txt) | 101 | – | – | – | 6 |
| [secondB](secondB.txt) | 101 | 0 | 1 | 0 | 372 |
| [checkC](checkC.txt) | 0 | 9 | 0 | 0 | 85 |
| [guardsPre](guardsPre.txt) | 0 | 34 | 0 | 0 | 100 |
| [buildPre](buildPre.txt) | 0 | – | – | – | 0 |
| [windowsPre](windowsPre.txt) | 0 | 11 | 0 | 0 | 22 |
| [checkguards](checkguards.txt) | 0 | 34 | 0 | 0 | 123 |
| [selectFace](selectFace.txt) | 0 | 1 | 0 | 0 | 1 |
| [pickedA](pickedA.txt) | 0 | 3 | 0 | 0 | 46 |
| [expandedA](expandedA.txt) | 0 | 1 | 0 | 0 | 37 |
| [buildFinal](buildFinal.txt) | 0 | – | – | – | 0 |
| [windowsFinal](windowsFinal.txt) | 0 | 11 | 0 | 0 | 25 |
| [without-marks-prev](without-marks-prev.txt) | 101 | 0 | 1 | 0 | 41 |
| [without-closing](without-closing.txt) | 101 | 0 | 1 | 0 | 42 |
| [without-prompt-first](without-prompt-first.txt) | 101 | 0 | 1 | 0 | 11 |
| [without-lifetime](without-lifetime.txt) | 101 | 1 | 3 | 0 | 153 |
| [without-row](without-row.txt) | 101 | 1 | 3 | 0 | 147 |
| [without-face](without-face.txt) | 101 | 0 | 4 | 0 | 144 |
| [without-next](without-next.txt) | 101 | 1 | 3 | 0 | 146 |
| [without-run](without-run.txt) | 101 | 4 | 5 | 0 | 108 |
| [without-unknown](without-unknown.txt) | 101 | 7 | 2 | 0 | 109 |
| [tablesFinal](tablesFinal.txt) | 0 | 32 | 0 | 0 | 274 |
| [guardsFinal](guardsFinal.txt) | 0 | 34 | 0 | 0 | 83 |
| [without-prompt](without-prompt.txt) | 101 | 0 | 1 | 0 | 36 |
| [buildHead](buildHead.txt) | 0 | – | – | – | 4 |
| [windowsHead](windowsHead.txt) | 0 | 11 | 0 | 0 | 26 |
| [tablesHead](tablesHead.txt) | 0 | 32 | 0 | 0 | 226 |
| [guardsHead](guardsHead.txt) | 0 | 34 | 0 | 0 | 80 |
| [fullHead](fullHead.txt) | 0 | 1372 | 0 | 4 | 7458 |
| [demosHead](demosHead.txt) | 1 | 32 | 2 | 0 | 1720 |
| [separateMark](separateMark.txt) | 0 | 1 | 0 | 0 | 36 |
| [without-marks](without-marks.txt) | 101 | 0 | 1 | 0 | 36 |
| [buildMark](buildMark.txt) | 0 | – | – | – | 3 |
| [windowsMark](windowsMark.txt) | 0 | 11 | 0 | 0 | 28 |
| [demosMark](demosMark.txt) | 0 | 34 | 0 | 0 | 750 |
| [volumesMark](volumesMark.txt) | 0 | – | – | – | 67 |
| [tablesMark](tablesMark.txt) | 0 | 32 | 0 | 0 | 189 |
| [guardsMark](guardsMark.txt) | 0 | 34 | 0 | 0 | 63 |
| [fullMark](fullMark.txt) | 0 | 1372 | 0 | 4 | 7581 |
