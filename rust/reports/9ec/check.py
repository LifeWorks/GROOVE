"""Check retirement at intermediate rates and subsequent live encounters."""
import hashlib
from pathlib import Path
import sys

here=Path(__file__).resolve().parent
sys.path.insert(0,str(here.parent/'9eb'))
import check as controls

rev='4726652b0cf37da32851014fb06a2eb5c310f609'
labels='reopen paused again fresh fresh2'.split()


def subset(name,keep,digest):
    rows=(here/name).read_bytes().splitlines(keepends=True)
    earlier=b''.join(r for r in rows if keep(r.split(b'\t')))
    assert hashlib.sha256(earlier).hexdigest()==digest


def ordered():
    assert controls.sha(here/'edits.tsv')=='17792bbb4574b119fe37e9b7c23bb1d6a927aee16aa86c601a395c4a093ac016'
    assert controls.sha(here/'parallel.tsv')=='deaf3746ae0ad2001ce0f82a9ac2df9fbcbb1c984f7026815823eabeaeb960aa'
    subset('edits.tsv',lambda r:b'-reopen' not in r[0],
           '1e9f381c5b4bb21cdfd9a13a0871038b06178a5ab008642f7a74225576469cea')
    subset('parallel.tsv',lambda r:b'-reopen' not in r[0],
           'd0ce672ac6a17ad00df8cd9e92a5d41dc3e3ec1a8a85547d2bbec4f5039be271')
    expected=controls.older()
    for kind in ('reverse','back','zero-back','equal-back'):
        for seed in range(1,5):
            for shape in ('box','sphere'):
                expected[f'{shape}-{kind}-{seed}-reopen']='off+original'
            expected[f'box-{kind}-{seed}-reopen-extra']='addC+off+original+addD+interval'
            expected[f'box-{kind}-{seed}-reopen-before']='off+original+addC+editB'
    return controls.verify_rows(here,expected,[264,792,2560,992,11432])


def spatial():
    assert controls.sha(here/'rates.tsv')=='26d1cfe7bf11398a025b053030cb6d2ddbdc222351af070d3a98594f1baae73a'
    subset('rates.tsv',lambda r:r[2].decode() not in labels,
           '82623d3f6df347036cabbf79605ccae2cd8ae58a361fd4ca98e1ab91239e0d18')
    rows=controls.read(here/'rates.tsv')
    missing={(case,seed,name) for case in 'plain labeled forward reverse dynamic'.split()
             for seed in ('1','17','832','5') for name in labels}
    hashes={}
    for row in rows:
        key=(row['variant'],row['seed'],row['case'])
        if key[2] in labels:
            missing.remove(key)
        first,last=int(row['first']),int(row['last'])
        assert int(row['shards'])==max(1,last-first)*int(row['ranks'])
        assert float(row['error'])<7e-15 and int(row['previous'])<=int(row['history'])
        alias={'paused':'reopen','fresh2':'fresh'}.get(key[2],key[2])
        same=(*key[:2],alias)
        files=[row[k+'_sha256'] for k in ('frames','counts','observations','changes')]
        assert hashes.setdefault(same,files)==files
    assert not missing and len(rows)==460
    assert sum(int(r['last'])-int(r['first'])+1 for r in rows)==4120
    keys='bonds breaks switches births deaths shards history weighted sourced previous retired'.split()
    assert [sum(int(r[k]) for r in rows) for k in keys]==[69,111,28,98,125,9260,2835,2683,31,64,12]
    assert [sum(int(r['retired']) for r in rows if r['case']==label) for label in labels]==[4,0,0,0,0]
    print('460 segments including all 360 earlier rows, 2683 weighted histories and 12 retirements')
    return rows


def verify(root,rows):
    controls.job(root,317404,rev,628)
    space=controls.job(root,317405,rev,27)
    assert len(controls.read(space/'space.tsv'))==93
    controls.job(root,317406,rev,539)
    folder=controls.job(root,317403,rev)
    assert (folder/'job.log').read_text().splitlines()[1]=='Driver '+rev
    assert controls.sha(folder/'rates.tsv')==controls.sha(here/'rates.tsv')
    for r in rows:
        path=folder/r['variant']/r['seed']/r['case']
        for name,key in [('merged.tsv','frames'),('counts.dat','counts'),
                         ('observables.dat','observations'),('changes.dat','changes')]:
            assert controls.sha(path/name)==r[key+'_sha256']
        assert len(list(path.glob('restart-*/rank-*.bin')))==int(r['shards'])
    print('Original spatial output and shard counts verified')


if __name__=='__main__':
    if not __debug__:
        raise SystemExit('assertions required')
    rows=spatial()
    result=ordered()
    if len(sys.argv)>1:
        base=Path(sys.argv[1])
        verify(base,rows)
        controls.verify_outputs(base,here,rev,317402,317409,*result)
