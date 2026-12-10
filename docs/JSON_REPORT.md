# SDP machine-readable report v0.1

```bash
cargo run -p sdp-cli -- inspect examples/simple_descent.json --json
```

The optional flag writes one JSON object to stdout; the default text interface is unchanged.
The report includes the task ID, required/current scale, selected hypothesis ID,
SDP score and decision, and evidence IDs, sources and scales from the selected hypothesis only.
It does not include evidence from other hypotheses.

## Guardian integration boundary

This is an unbound report, not a complete Causal Care-Case envelope.
A trusted Guardian adapter must attach the actual Care-Case ID and snapshot digest,
validate the report against its schema, and run Guardian policy evaluation.
The CLI does not invent these binding fields or claim that evidence provenance is authenticated.

An SDP Commit is not permission to execute. The existing collapse algorithm is unchanged.
The confidence field is an algorithmic score, not a calibrated probability. The sample
currently scores 1.0 because the existing prior-plus-average formula clamps the score.
A required Pico scale is exported even when the actual scale is Micro; Guardian must hold
such a case. The exporter rejects ambiguous identifiers, missing sources and unsupported scales.

Run the CLI integration tests with:

```bash
cargo test -p sdp-cli
```

Next: implement the trusted Python binding adapter and a cross-repository replay test.
