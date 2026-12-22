P=/usr/lib/linux-tools-6.8.0-155/perf; B=${1:-fp}; cd ~/plain
export PINBENCH_WORK_DIR=$HOME/plain/scratch PINPROFILE_ONLY=sql_prepared_plain PINPROFILE_WAL=2 PINPROFILE_ROWS=20000 PINPROFILE_UPDATES=10 PINPROFILE_COMMITS=1500
timeout 90 sudo -E $P record -e cpu-clock -F 2000 -g -o $B.data bin/$B writepath > $B.csv 2> $B.err; tail -2 $B.err; head -8 $B.csv
echo ==== self
timeout 60 sudo $P report -i $B.data --no-children -g none --percent-limit 0.7 --stdio 2>/dev/null | grep -v '^#' | grep . | head -45
echo ==== children
timeout 60 sudo $P report -i $B.data --children -g none --percent-limit 1.5 --stdio 2>/dev/null | grep -v '^#' | grep . | head -75
