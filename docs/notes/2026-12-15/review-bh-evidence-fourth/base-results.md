## Branch attribution under N-322

I built the merged main parent 55426477 and, because main advanced during the run, repeated the findings on f31f1d77. See `checked-{fixed,backward,quick,nonpress}.out`, `equal.out`, `savelive.out`, `repeat.out` and the `current-*.out` files. The two main builds agree.

* Main has no such refusal. Its view takes the intervening click as a real press. On-label A and distant B can therefore also give 12/3600 after Undo or 14/4200 after Redo against 18/5400 without B. The middle press acts on Dimension, including a redundancy message. The trial explicitly refuses it and still lets it determine the later click. In the converse, main gives 12/3600 with **and** without the extra click. Only the trial opens Value from the rejected label, giving 18/5400.
* In the keyboard case main takes the first 14. The third click does not reopen Value. It saves 14/4200 with Return and 12/3600 without. Neither main produces the trial's 18/5400 after that Return. In the one-press row version both main controls and both main retries still open Value and save 18/5400.
* In the queued text case all three fast main runs per build saved 14/4200, including the runs where Undo held focus. The same was true without the early Return. Main and the trial share the focus peculiarity. The overwritten value at the new answer refresh is a trial difference.
* Both main builds retain the 45 mm Width display issue described below. The Equal refusal and saved bytes agree with the trial. I found no distinct N-101 failure caused by the rectsize1 merge.
