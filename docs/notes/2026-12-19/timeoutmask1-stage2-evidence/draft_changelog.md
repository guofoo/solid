**A late answer keeps its own reason, and a finished exact body is not thrown away** (`timeoutmask1`, decision N-475)

When an exact build finishes after its processor-time allowance has run out, Solid now keeps
the finished exact body instead of throwing it away and reporting a timeout (at both the
first five-second allowance and the display's two-minute final allowance). A refusal with a
reason in plain words, or an input error that the exact attempt returns after the allowance,
is now reported in its own words instead of "Exact geometry timed out", and a finishing or
radial-hole pattern command whose refusal comes back late is refused instead of inserting a
broken row. A build cancelled by a newer edit stays cancelled even when its exact attempt
had already timed out.

**Still open**

- If the exact attempt genuinely stops at a checkpoint for time (or defers while an earlier
  timed-out worker is still retiring) before reaching validation, and the triangle preview
  also returns an error, Solid still reports the timeout's words (2 of 6 timeout cases in
  the `timeoutmask1` table: early-stopped refusals/input errors where preview fails, and
  early-stopped exact-only refusals where preview succeeds; the display's two-minute final
  pass normally reaches the refusal).
