from summary import *
times()
s=(D/'body').read_text()
s=s.replace('MORE','| 3500000 | 3942.613178 | 23/32, 15/16 | 4.536299e−10 |')
s=s.replace('Hand volume and area are','The surviving inner chamfer leg is 1.5 − 2(2 − √2). Subtracting the chamfered cavity and adding both skins and the bottom ring gives').replace('All rows below','All four rows below')
s=s.replace("`spot_in.log` and `spot_out.log` show both points strictly inside their trims for the first three, no candidate carrier and bounded acceptance changing to refusal.","I saved and reopened all four `bevel_*.solid.unchecked` documents on both trees. `reopen_after.log` shows each point and foot inside its trim, no candidate carrier and a passing bound. All eight nets match byte for byte in `more_before.log`, `more_after.log` and `more_out.log` when comparing the NET records.")
s=s.replace('Both callers use','The parent and candidate use')
s=s.replace('WORDS',(D/'wordtext').read_text().strip()).replace('OTHER',(D/'othertext').read_text().strip())
s=s.replace('The small covered fillet from read 3 also remains.', 'The small covered fillet from read 3 also remains. Five exact fillet volumes exceeded the engine’s internal doubt but rounded correctly at 0.001, with maximum error 0.00028527.')
s=s.replace('The trial adds the unproved-middle explanation.', 'The trial adds that the middle is on the offset but the face is unproved.')
s=s.replace('These distances describe the displaced plane origin, not a translated sketch.', 'These distances measure the displacement of the stored plane origin.')
l=['Starts from `date` on 22 December 2026 PST. Review began 04:59:52. Serial release offline, four build jobs and test threads, 120 CPU seconds per engine build. Counts are test functions passed/failed/ignored. Commands and full logs are beside `runs.tsv`.','', '```text','Run                Start    Exit P/F/I    s']
for n,dt,rc,p,f,i,t in list(csv.reader(open(D/'runs.tsv'),delimiter='\t'))[1:]:
 l.append(f'{n:18} {dt.split()[3]} {rc:>3}  {p}/{f}/{i} {t:>4}')
l+=['```','','The first replay unwrapped a rejected sketch. The first synthetic harness referenced an old helper. Both were corrected. The first open-cavity gap fixture returned kernel status 1001 on cloned bodies in syn_after2 and syn_before. I replaced it with the rotated closed cavity and reran the gap separately. The first charge retries on clones also returned 1001. The reported retries used the original bodies. The first refinement stopped at the Y = 4 million refusal. Both bracket runs recorded that refusal and continued.', '', 'I did not run the app, windows, demos, whole crates, export-test changes or node runs. No window was needed. I did not replay old timing loops, forced previews or intermediate take-outs from earlier rounds. Thresholds are sampled, without an exhaustive search of all coordinates or angles.', '', 'END']
(D/'report.md').write_text(s.replace('RUNS','\n'.join(l)))
