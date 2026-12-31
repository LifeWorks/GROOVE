#!/bin/bash
# Installed integration checks. Called by io05_accept.pbs after the literal guide commands.
set -euo pipefail
rev=$1
dist=$2
cache=$3
wheel=$4
py=$5
root=$PWD
sources="$root/packages-check/source"
scripts="$sources/rust/python/tests"
base="$root/packages-check/base-env/bin/python"
notebook="$root/packages-check/lab-env/bin/python"
full=$GROOVE_PYTHON
[[ $root == */target/pbs/"$PBS_JOBID" && $rev =~ ^[a-f0-9]{40}$ ]]
test -x "$base" && test -x "$notebook"
mkdir independent
cd independent
# Run the released quick start in an isolated home. Block 2 is the source-build alternative.
mkdir walkthrough
(
    cd walkthrough
    export HOME="$PWD/home"
    mkdir "$HOME"
    ln -s "$dist/SHA256SUMS"
    ln -s "$GROOVE_TEST_SERIAL"
    awk '/^```bash$/{i++; emit=i!=2; next} /^```$/{emit=0} emit' \
        "$sources/docs/getting-started.md" > first.sh
    grep -q 'sha256sum --check --strict' first.sh
    grep -q '^cmp .*counts.csv' first.sh
    bash -eu -o pipefail first.sh
    cmp "$HOME/Apps/GROOVE/v1.1.0/bin/groove" "$GROOVE_TEST_EXECUTABLE"
)
echo "PASS literal package selection, quick start, restart and joined count guide"
export GROOVE_PYTHON=$base
"$base" -IB "$scripts/studio_profiles.py" base
GROOVE_PYTHON="$notebook" "$notebook" -IB "$scripts/studio_profiles.py" notebook
GROOVE_NOTEBOOK_DIR="$sources/docs/examples" "$notebook" -IB "$scripts/pynotebook.py"
"$base" -IB "$scripts/studio_doctor.py" base
GROOVE_PYTHON="$full" "$full" -IB "$scripts/studio_doctor.py" full

# Read the two retained original provider records in the base and full installations.
mkdir -p models/reference
(
    cd models
    ln -s "$sources" source
    cp "$STUDIO_BASELINE/../378383.bcm11/"{cube,local}.json reference/
    sha256sum reference/*.json
    project=source/rust/tests/fixtures/sites/replay
    groove model pack "$project/model.inp" --coordinates "$project/coords.txt" --out cli.json
    "$base" -IB "$scripts/model_project.py" base
    GROOVE_PYTHON="$full" "$full" -IB "$scripts/model_project.py" compat
    cp -R "$project" replay
    mkdir examples
    mv replay examples/
    awk '/^```python$/{block=1;next}/^```$/{block=0} block' source/docs/studio-model-projects.md > guide.py
    grep -F 'ModelProject(' guide.py
    "$base" -IB guide.py
    cmp cli.json python.json
    echo "PASS literal base wheel model guide and CLI JSON identity"
)

# Reuse verified example inputs only. Both shells execute the guide without activating a venv.
awk '/^```sh$/{block=1;next} /^```$/{block=0} block' "$sources/docs/migration-tool.md" > commands.sh
grep -qx 'groove migrate check ../migrated-study' commands.sh
for shell in bash fish; do
    mkdir -p "$shell/project/docs"
    cp -R "$sources/docs/migration-examples" "$shell/project/docs/"
    (
        cd "$shell/project"
        while IFS= read -r line; do
            if [[ $shell == fish ]]; then fish --no-config -c "$line"
            else bash --noprofile --norc -c "$line"; fi
        done < ../../commands.sh
        diff -qr docs/migration-examples "$sources/docs/migration-examples"
        "$base" -IB -m groove migrate inspect docs/migration-examples --json > report.json
    )
done
diff -qr bash/migrated-study fish/migrated-study
cmp bash/project/report.json fish/project/report.json
cp -R bash/migrated-study trusted-copy
"$notebook" -IBu "$scripts/studio_migrate_pair.py"
echo "PASS installed static migration in Bash and Fish, then known scripts and notebooks"

bash "$root/source/rust/pbs/studio_upgrade_wheel.sh" "$sources" "$wheel" "$py"

for profile in desktop movie simularium; do
    "$py" -IB "$sources/rust/python/install.py" "$wheel" "$PWD/$profile" \
        --profile "$profile" --wheelhouse "$cache" > "$profile.log" 2>&1 || { tail -20 "$profile.log"; exit 1; }
    export GROOVE_PYTHON="$PWD/$profile/bin/python"
    mkdir "case-$profile"
    (
        cd "case-$profile"
        case $profile in
            desktop)
                "$GROOVE_PYTHON" -IB "$scripts/studio_doctor.py" desktop
                env LD_LIBRARY_PATH="$LD_LIBRARY_PATH:$X11_LIB" timeout 150 \
                    xvfb-run -a -s '-screen 0 1600x1024x24 +extension GLX' \
                    "$GROOVE_PYTHON" -IBu "$scripts/pygui.py" studio ;;
            movie) "$GROOVE_PYTHON" -IBu "$scripts/studio_movie.py" ;;
            simularium) "$GROOVE_PYTHON" -IBu "$scripts/studio_exchange.py" ;;
        esac
    )
    echo "PASS $profile without the provider in the installed distribution"
done

mkdir native
tar -xzf "$dist/groove-studio-1.1.0-${rev:0:12}-linux-x86_64.tar.gz" -C native --strip-components=1
(cd native && sha256sum -c --strict --quiet SHA256SUMS)
grep -Fx "Source revision $rev" native/BUILD.txt
for alias in gui studio; do
    PATH="$PWD/native/bin:$PATH" GROOVE_PYTHON="$PWD/absent" groove "$alias" --native --version |
        grep -Fx 'groove-studio 1.1.0'
done
PATH="$PWD/native/bin:$PATH" GROOVE_PYTHON="$PWD/absent" groove studio --version | grep -Fx 'groove-studio 1.1.0'
echo "PASS both command routes into the standalone native archive"
