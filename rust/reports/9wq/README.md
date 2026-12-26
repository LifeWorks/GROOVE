# Finding issue references

[366126](366126.log.txt) indexed 1,861 commit subjects and 2,068 lines
from tracked documentation, reports and source at `b5e5b48a`. It found
3,634 distinct links. The [driver](../../pbs/issue_index.pbs) produces
`candidates.tsv`, `mentions.txt` and `commits.tsv` in the job directory.
The log gives their checksums. See [invocation](queue.tsv) and [receipt](receipts.tsv).

Use these files to locate source and evidence. A reference alone cannot
prove a fix. This job has no GitHub write operations. The reviewed
outcomes are in the [issue ledger](../../ISSUE_RESOLUTION_AUDIT.tsv).
