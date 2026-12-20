export CARGO_BUILD_JOBS=4 RUST_TEST_THREADS=4
for rev in 8ad485e5 bad73086;do
 sh ./reread.sh "$rev" pause track piece
 sh ./reread.sh "$rev" law
 sh ./reread.sh "$rev" sweep toggle isolated
done
sh ./replay2.sh
python3 ./mutations2.py >mutations2.txt 2>&1
