# One directory setup per rigid rank

Move the shared directory creation out of the per-file open operation.
This eliminates three redundant create_dir_all calls per rank on a
profiled rigid launch. Keep exclusive file creation and every model,
scheduler, checkpoint and exchange decision. Do not add a barrier to
the production path.

Repeat the 9tp rigid two-node protocol and 9tq restart chain. Require
identical 9tq rows, every 9tp scientific digest, family counts and all
non-time fields, after accounting for observed host names. Record the
raw timings and any placement differences. Compare the median of
per-launch rank maxima, with the full entry and 20-step costs separate.
Do not infer a portable speedup from a single allocation.
