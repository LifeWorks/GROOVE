# GROOVE 0.5.0 integration acceptance

**Candidate preparation in progress.** The [active gates](IONERDSS_REMAINING_WORK.md)
and [matrix](IONERDSS_FEATURE_MATRIX.tsv) are authoritative pending the
frozen package and regression checks. This page confers no release approval.

[Audit](IONERDSS_FEATURE_AUDIT.md) · [Acceptance criteria](IONERDSS_DEFINITION_OF_DONE.md)
· [Analysis measurements](IONERDSS_PERFORMANCE_REPORT.md) · [User guides](../docs/README.md)
· [Candidate notes](releases/v0.5.0.md)

The [original implementation](reports/io05/audit/) is frozen at
ioNERDSS 2.2.5. The [installed API](reports/io05/python-api/) preserves
the sixteen top-level names through two integrated facades and fourteen
optional external bindings. The [separate profile checks](reports/io05/extras/)
and [worked examples](reports/io05/guides/) cover real execution.
The optional M09 and M10 rows carry no parity claim. Retain the distinction
between the native Rust engine, the Python presentation layer and the
pinned external functionality.
