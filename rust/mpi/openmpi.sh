# Source in a Bash job or subshell. Leave an already loaded installation in
# control in auto mode. An explicit major selects Kodiak's corresponding tree.
groove_openmpi() {
    local request=${GROOVE_OPENMPI:-auto} root=${GROOVE_MPI_PREFIX:-}
    local wrapper banner version major launcher text field directory
    case $request in
        4|5|auto) ;;
        *) echo "Expected GROOVE_OPENMPI=auto, 4 or 5" >&2; return 2 ;;
    esac
    if [[ -z $root ]]; then
        case $request in
            5) directory=/usr/local/openmpi/5.0.8 ;;
            4) directory=/cm/shared/apps/openmpi4/gcc/4.1.8 ;;
            auto)
                if [[ -z ${MPICC:-} ]] && ! command -v mpicc >/dev/null; then
                    directory=/cm/shared/apps/openmpi4/gcc/4.1.8
                fi ;;
        esac
        if [[ -n ${directory:-} && -x $directory/bin/mpicc ]]; then root=$directory; fi
    fi
    if [[ -n $root ]]; then
        [[ $root = /* && -x $root/bin/mpicc ]] || {
            echo "No mpicc in $root/bin" >&2; return 2;
        }
        unset OPAL_PREFIX
        export MPICC="$root/bin/mpicc" PATH="$root/bin:$PATH"
        export LD_LIBRARY_PATH="$root/lib:$root/lib64${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    fi
    wrapper=$(command -v "${MPICC:-mpicc}") || {
        echo "Load Open MPI 4 or 5 or set GROOVE_MPI_PREFIX" >&2; return 2;
    }
    banner=$("$wrapper" --showme:version) || return 2
    if [[ ! $banner =~ ^[^:]+:\ Open\ MPI\ ((4|5)\.[0-9]+\.[0-9]+)([[:space:]]|$) ]]; then
        echo "Unsupported mpicc ($banner). Use rust/rsmpi for MPICH." >&2; return 2
    fi
    version=${BASH_REMATCH[1]}
    major=${BASH_REMATCH[2]}
    [[ $request == auto || $request == "$major" ]] || {
        echo "Requested Open MPI $request, found $version" >&2; return 2;
    }
    for launcher in mpiexec mpirun; do
        field=$(command -v "$launcher") || { echo "Missing $launcher" >&2; return 2; }
        [[ $(dirname "$wrapper") -ef $(dirname "$field") ]] || {
            echo "Mixed MPI installation ($wrapper and $field)" >&2; return 2;
        }
        text=$("$field" --version) || return 2
        if [[ ! $text =~ ^[^[:space:]]+\ \((Open\ MPI|OpenRTE)\)\ ([^[:space:]]+) ||
              ${BASH_REMATCH[2]} != "$version" ]]; then
            echo "Incompatible $launcher for Open MPI $version ($text)" >&2; return 2
        fi
    done
    export MPICC="$wrapper" GROOVE_OMPI_VERSION="$version"
    export GROOVE_OMPI_LIBDIRS
    GROOVE_OMPI_LIBDIRS=$("$wrapper" --showme:libdirs) || return 2
    [[ -n $GROOVE_OMPI_LIBDIRS ]] || return 2
    if [[ $major == 4 ]]; then
        export GROOVE_OMPI_SHM=vader
        if [[ $root == /cm/shared/apps/openmpi4/gcc/4.1.8 ]]; then export OPAL_PREFIX="$root"; fi
    else
        export GROOVE_OMPI_SHM=sm
        export PRTE_MCA_prte_tmpdir_base=${PRTE_MCA_prte_tmpdir_base:-/tmp}
    fi
    # Opt in only on multi-host allocations with a verified common interface.
    # The runtime bootstrap and the MPI data transport have distinct settings.
    if [[ -n ${GROOVE_MPI_IFACE:-} ]]; then
        export OMPI_MCA_btl_tcp_if_include="$GROOVE_MPI_IFACE"
        if [[ $major == 4 ]]; then
            export OMPI_MCA_oob_tcp_if_include="$GROOVE_MPI_IFACE"
        else
            export PRTE_MCA_prte_if_include="$GROOVE_MPI_IFACE"
        fi
    fi
}

# Both supported releases can resolve as libmpi.so.40. Check the actual file.
groove_mpi_link() {
    local resolved directory
    resolved=$(ldd "$1" | awk '$1 ~ /^libmpi\.so/ {print $3}') || return 2
    for directory in $GROOVE_OMPI_LIBDIRS; do
        if [[ -f $resolved && $resolved -ef $directory/libmpi.so ]]; then return 0; fi
    done
    echo "$1 resolves libmpi to $resolved. Expected a library from $GROOVE_OMPI_LIBDIRS" >&2
    return 2
}

groove_openmpi || return $?
