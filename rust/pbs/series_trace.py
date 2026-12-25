"""Log observations and existing selection draws in a PBS copy only."""
from pathlib import Path

path = Path("rust/src/assembly.rs")
source = path.read_text()
draw = "if scan.consider(Association::Pair(key), prob, draw) {"
propose = "trial.bind_sites(rule, proposal, &mut frozen)?;"
assert source.count(draw) == source.count(propose) == 1
source = source.replace(draw, '''if matches!((x,y), (0,3) | (3,0)) {
                    eprintln!("visit {} {} {:.17e} {:.17e} {:.17e} {}", self.iteration+1, i,
                              distance(trial.position(a),trial.position(b)), draw, prob,
                              trial.particles[0].states[0]);
                }
                '''+draw)
source = source.replace(propose, '''let old_rejected = trial.sites.rejected;
                    '''+propose+'''
                    if matches!((x,y), (0,3) | (3,0)) {
                        eprintln!("proposal {} {} {} {}", self.iteration+1, i, trial.particles[0].states[0],
                                  trial.sites.rejected.iter().zip(&old_rejected).position(|(a,b)| a!=b)
                                  .map_or(-1,|n| n as i32));
                    }''')
path.write_text(source)
