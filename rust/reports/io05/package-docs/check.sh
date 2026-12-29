mkdir "$run"/{cpu,wheel,legacy}
rev=$REVISION
for target in cpu wheel legacy; do
    out="$run/$target"
    if [[ $target == legacy ]]; then rev=d6493a2a1a0cb7f150a77594b10125b3aa224341; fi
    files=(README.md docs/{README,getting-started,kodiak,studies}.md docs/examples/{kodiak,study}.pbs rust/README.md LICENSE)
    if [[ $target == wheel ]]; then
       files+=(gui.py rust/python rust/IONERDSS.md)
    else
       files+=(rust/{COMPATIBILITY,TESTING,DOWNSTREAM,SERIAL_EXCHANGE,UPSTREAM_COMPATIBILITY,MPI_COMPATIBILITY,MPI_TUNING_GUIDE,RSMPI_INSTALLATION}.md rust/{mpi,rayon,hybrid,rsmpi}/README.md rust/releases)
    fi
    git archive "$rev" "${files[@]}" | tar -xf - -C "$out"
    echo "$target $rev"
    "$py" -B rust/tools/package_guides.py --prepare "$rev" "$out"
    "$py" -B rust/tools/package_guides.py "$out"
    if [[ $target != legacy ]]; then
        bash -n "$out/docs/examples/batch.pbs"
        fish --no-config -n "$out/docs/examples/workflow.sh"
    fi
done
git archive "$REVISION" rust/pbs | tar -xf - -C "$run"
bash "$run/rust/pbs/check_output.sh"
echo PASS
