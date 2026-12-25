# Retain independently reviewed updates after the tenth comparison

Use the 352492 review and require exactly the 34 differences covered by
[9rd](../9rd/README.md), [9ru](../9ru/README.md) and [9rv](../9rv/README.md).
Reconcile the old and new digests, production job and raw data. Keep all
dropped columns unchanged. Archive the 29 trajectory tables plus the
shard traffic table, and use the original four profile tables in 9qa.
Repeat on the complete 9qa manifest before publishing references for the
next common revision. Any extra difference requires separate review.
Preserve the original 9qa strict verdict and all old references.
