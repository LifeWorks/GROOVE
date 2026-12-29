# Run with Bash or Fish in a fresh copy of rust/tests/fixtures/sites/replay.
# Each step uses the simulation only through the installed CLI.
groove --version || exit 1
groove doctor || exit 1
groove model show --json model.inp > model.json || exit 1
groove model edit model.inp --set nItr=7 --out longer.inp || exit 1
groove check longer.inp || exit 1
groove run model.inp -c coords.txt -s 123 --out direct || exit 1
groove run model.inp -c coords.txt -s 123 --until 2 --out first || exit 1
groove restart model.inp -r first/restart.rsdat --out second || exit 1
groove export join counts first/copy_numbers_time.dat second/copy_numbers_time.dat > joined.csv || exit 1
groove analyze counts --column 'A(c)' direct/copy_numbers_time.dat > counts.csv || exit 1
groove plot counts.csv --y 'A(c)' --title 'Sites & time' --y-label 'Count' --ylim 0 4 --out counts.svg || exit 1
groove batch start model.inp -c coords.txt --out replicas --indices 1,2 --seeds 123,124 --jobs 2 > started.json || exit 1
groove batch status replicas > status.json || exit 1
groove inspect --json replicas > runs.json || exit 1
groove analyze ensemble --json --column 'A(c)' replicas/1/DATA/copy_numbers_time.dat replicas/2/DATA/copy_numbers_time.dat > ensemble.json || exit 1
groove analyze sizes replicas/1/DATA/histogram_complexes_time.dat > sizes.csv || exit 1
groove analyze transitions --type A direct/transition_matrix_time.dat > transitions.csv || exit 1
groove analyze lifetimes --type A direct/transition_matrix_time.dat > lifetimes.csv || exit 1
