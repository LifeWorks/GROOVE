# Distributed losses and crossings

[368349](368349.log.txt) at [ef70a92b](queue.tsv) passed all [six segments](combined.tsv). The [driver](../../pbs/domain_turnover.py) compares a one-owner run with a four-owner run to step 4, continued with two owners and two workers each. Both trajectories include the shared restart frame. The reader merged 190 ordinary records and 46 target records, with matching coordinates, counts and events across layouts (#485).

Ordinary rates produced 18 creations, 4 losses and 11 crossings. With reverse passage disabled to isolate a deficit, target counts required one crossing, one replacement and one loss. The [selection](../../src/distributed/space/assemblies/additions/turnover.rs) routes eligible IDs to owners of priority intervals, scans totals and returns selected losses to their owners. The original restriction on gathering during an ordinary step remains active (#486).
