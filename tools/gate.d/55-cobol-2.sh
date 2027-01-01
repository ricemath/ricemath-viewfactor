step "COBOL: extended scalar and polygon replay"
cobol_replay_dir=target/cobol-replay
mkdir -p "$cobol_replay_dir"
python3 -I cobol/gen.py --cases "$cobol_replay_dir/scalars.bin"
cobc -x -free -fstatic-call -Icobol/copy -Icobol/test \
  -o "$cobol_replay_dir/test-fixtures" cobol/test/test-fixtures.cob \
  target/release/libricemath_viewfactor_capi.a -lm -ldl -lpthread
"$cobol_replay_dir/test-fixtures" "$cobol_replay_dir/scalars.bin"
python3 -I cobol/gen_polygon.py "$cobol_replay_dir/polygons.bin"
cobc -x -free -fstatic-call -Icobol/copy \
  -o "$cobol_replay_dir/test-polygon" cobol/test/test-polygon.cob \
  target/release/libricemath_viewfactor_capi.a -lm -ldl -lpthread
"$cobol_replay_dir/test-polygon" "$cobol_replay_dir/polygons.bin"
