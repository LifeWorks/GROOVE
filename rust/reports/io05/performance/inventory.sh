cd "$run"
"$py" -B - "$repo/../../../target/pbs" "$base" <<'PY'
from pathlib import Path
import sys,os,collections
files = {"copy_numbers_time.dat", "histogram_complexes_time.dat","transition_matrix_time.dat"}
by=collections.defaultdict(list)
roots=collections.Counter()
skip={"PDB","PDBS","COMPLEXES","RESTART", "RESTARTS", "src", "rust", "source","tools","vendor","bin","test","cargo","home","build","baseline","target","old","inputs","docs","reference","site-packages","install","copies","samples","sample_inputs","VALIDATE_SUITE","pinned","pack","dist","python","CMakeFiles","_build"}
count=0
for parent in map(Path,sys.argv[1:]):
 for job in sorted(parent.resolve().glob('37*.bcm11'),reverse=True):
    for start,dirs,names in os.walk(job):
        count+=1
        rel=Path(start).relative_to(job)
        if len(rel.parts)>=6 or 'DATA' in rel.parts: dirs[:]=[]
        else:
            dirs[:]=[d for d in dirs if d not in skip and d[0]!='.' and not any(k in d for k in ('source','cargo','rustc','-x86_64','build','-sys','toolchain','worktree','unpack'))]
        if files.intersection(names):
            for f in files.intersection(names):
                file=Path(start)/f
                if file.is_file(): by[f].append((file.stat().st_size,str(file)))
            roots[str(job)]+=1
        if count > 65000: break
    if count > 65000:break
print(count,len(roots),roots.most_common(4))
with open("list.tsv","w") as out:
 for f,rows in by.items():
    print(f,len(rows))
    for i,(size,path) in enumerate(sorted(rows,reverse=True)):
      print(size,path,sep="\t",file=out)
      if i<3:print(size,path)
PY
