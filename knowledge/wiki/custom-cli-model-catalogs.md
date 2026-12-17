# Custom CLI model catalogs

User confirmed that custom-cli executes tasks but does not expose `/models` or another catalog command. An OpenAI-compatible serving protocol does not imply CLI metadata discovery. Automatic catalog retrieval cannot be claimed without a supported CLI contract.

The Models editor accepts company-provided IDs one per line or observed JSON. Manual IDs carry an operator-configured source and unavailable CLI version. They remain local profile metadata and survive reopening. Saving or reopening the editor does not invoke the CLI. Verify models uses the configured CLI directly and spends one minimal generation per listed model. A selected execution model still needs the real CLI argument containing `{model}`.

Trace: R-73 / UC-62 / QAS-67 / DD-80. Evidence: `tests/test_custom_model_catalog.py` exercises the actual JavaScript parser; `operator_catalog_is_durable_without_a_discovery_job` checks persistence and absence of a subprocess job.

The Korean native dialog was verified on the exact macOS CI binary in stable v0.1.2; cancellation preserved the existing goal and reviewed plan. Both native platform validation suites include parser/persistence contracts. IDs remain operator assertions, and the working custom-cli CLI was not invoked with an unsupported catalog command.

GitHub #1352 separates automatic catalog work from explicit verification. The metadata queue carries the explicit recheck intent, so a cached success cannot hide executable or model changes. The timeout is per profile and uses a 120-second default. A failed recheck replaces the previous success, and the model pickers only offer currently verified manual IDs. Avoid applying results from a probe whose profile or model list changed while it was running.

The portable `model_probe_subprocess` test uses a real child executable through the native metadata requests. Its invocation log distinguishes cached discovery from explicit verification. The same fixture reproduces a timeout at one second and succeeds with a larger limit. Both tests were run locally on x64 Windows in UTM.
