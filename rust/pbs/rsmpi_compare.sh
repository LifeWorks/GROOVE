# Common driver for the matched single and two-host evaluation.
rev=${REVISION:?}
[[ $rev =~ ^[0-9a-f]{40}$ ]]
echo "Testing $rev, driver $driver"
hostname
export LC_ALL=C TMPDIR="$run/tmp"
export OMPI_BUILD="${OMPI_BUILD:?}" MPICH_BUILD="${MPICH_BUILD:?}"
export PBS_ROOT="$PWD/target/pbs"
for backend in ompi mpich; do
    id=$OMPI_BUILD
    if [[ $backend == mpich ]]; then id=$MPICH_BUILD;fi
    [[ $id =~ ^[0-9]+\.bcm11$ ]]
    root="$PBS_ROOT/$id"
    test "$(cat "$root/revision")" = "$rev"
    test "$(cat "$root/backend")" = "$backend"
    test "$(tail -1 "$root/job.log")" = exit=0
    (cd "$root/cargo/release" && sha256sum --quiet --strict --check "$root/binaries.sha256")
    echo "$backend $id"
done
git archive "$rev" rust/tests/fixtures/pair/{distributed_many.inp,distributed_many.txt,A.mol,R.mol} \
    sample_inputs/VALIDATE_SUITE/bimolecular_reversible/rev_3D/{parms3d.inp,A.mol,R.mol} \
    sample_inputs/VALIDATE_SUITE/unimolecular_reverse/{uni_reverse.inp,A.mol} |
    tar -xf - -C "$run/source"
cd "$run"
lscpu >hardware.txt
sort "${PBS_NODEFILE:?}" |uniq -c |tee allocation
awk -v n="$NODES" '$1!=64/n{exit 1} END{if(NR!=n)exit 1}' allocation
if [[ $NODES == 2 ]]; then
    peer=$(awk -v here="$(hostname -s)" '{split($2,h,".");if(h[1]!=here)print $2}' allocation)
    address=$(getent ahostsv4 "$peer" |awk 'NR==1{print $1}')
    iface=$(ip -o route get "$address" |awk '{for(i=1;i<NF;i++)if($i=="dev"){print $(i+1);exit}}')
    [[ -n $iface ]]
    echo "TCP interface $iface"
    export OMPI_MCA_btl_tcp_if_include="$iface" FI_TCP_IFACE="$iface"
fi
find source -type f -print0 |sort -z|xargs -0 sha256sum >manifest.sha256
python3 -Bu source/rust/pbs/rsmpi_compare.py
sha256sum --quiet --strict --check manifest.sha256
