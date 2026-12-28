# Shared by the upgrade job and its archive-selection check.
# Assign the archive path and the canonical solver for that generation.
groove_serial_package() {
    local files=("$1"/*.tar.gz) file
    if [[ ${#files[@]} != 1 || ! -f ${files[0]} ]]; then
        echo "Expected a single serial archive in $1" >&2
        return 1
    fi
    file=${files[0]##*/}
    if [[ ! $file =~ ^(groove|nerdss-rs)-([a-f0-9]{12})-([[:alnum:]_.-]+)[.]tar[.]gz$ ||
          $file == *-mpi.tar.gz || $file == *-ompi[45].tar.gz ]]; then
        echo "Expected a GROOVE serial archive, found $file" >&2
        return 1
    fi
    serial_archive=${files[0]}
    serial_tool=${BASH_REMATCH[1]}
    serial_revision=${BASH_REMATCH[2]}
}
