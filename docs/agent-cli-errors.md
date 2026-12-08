# Agent CLI failures

AgentConductor classifies failure evidence before choosing whether to retry, wait, try a reviewed fallback, or ask the operator to act. This applies to coordinator and task subprocesses. The quota probe also classifies the CLI's account or setup state. AgentConductor keeps the original provider output in the run logs. Message IDs below refer to the English and Korean catalogs.

## Shared policy

| Kind | Evidence | Behavior | Message ID |
| --- | --- | --- | --- |
| `unreachable` | Structured `provider.transport`, connection refused, DNS failure, or a connect timeout | Record a 60-second restriction. A reviewed, available fallback can take over. A worker without a fallback reports failure. | `failure.common.unreachable` |
| `transient_capacity` | Model at capacity or overloaded, suggestion to try another model | The coordinator retries up to three times with a 30-second pause before considering fallback. A worker uses its retained 60-second retry reservation. | `failure.common.transient_capacity` |
| `rate_limit` | HTTP 429 or request-rate wording | Use a reviewed fallback or wait until the reset. Without either, the operator can schedule a retry. | `failure.common.rate_limit` |
| `account_quota` | Usage-limit event, quota wording, or a current quota window at 0% remaining | Use a reviewed fallback or wait for the reset. If time is unknown, keep the restriction until an operator action or a newer available observation. | `failure.common.account_quota` |
| `spend_cap` | Workspace spend-cap wording | Same scheduling behavior as account quota. | `failure.common.spend_cap` |
| `unavailable` | HTTP 503 or provider temporarily unavailable | Use a reviewed fallback or wait for a reset when supplied. | `failure.common.unavailable` |
| `signed_out` | A provider or configured profile reports a sign-in failure | Block and show the provider's sign-in remedy. | `failure.common.signed_out` |
| `account_mode` | Quota probe expects a subscription login | Block the probe and explain the required login mode. | `failure.codex.account_mode` |
| `first_run_setup` | The CLI requires first-run setup | Block and ask the operator to complete setup. | `failure.common.first_run_setup` |
| `trust_prompt` | A project trust prompt remains in the Claude quota terminal | End the probe after at most two responses and show the manual remedy. | `failure.common.trust_prompt` |
| `timeout` | Process deadline reached | A first goal rewrite can ask once more within the original time budget. Other coordinator calls fail. A worker uses the existing retained-work timeout recovery. | `failure.common.timeout` |
| `invalid_reply` | A coordinator exits successfully without the requested JSON | Ask one more time with the original failure detail. | `failure.common.invalid_reply` |
| `lease_contention` | The repository or session lease is held | Show the existing retry prompt. Workflow lock acquisition retains its bounded retry window. | `failure.common.lease_contention` |
| `cancelled` | Operator stop marker | Stop the current attempt without another policy retry. | `failure.common.cancelled` |
| `task_failure` | Other CLI errors, failed exits, or unsupported evidence | Retain the output and report the failure. | `failure.common.task_failure` |

## Provider rules

| Provider | Kind | Evidence | Action and operator message |
| --- | --- | --- | --- |
| Claude Code | `first_run_setup` | Initial setup screen or style selection | Block the quota probe. Complete setup and sign in. `failure.claude.first_run_setup` |
| Claude Code | `signed_out` | `loggedIn: false`, login-selection or expired OAuth output | Block and ask the operator to run `/login`. `failure.claude.signed_out` |
| Claude Code | `trust_prompt` | Folder-trust and screen-reader prompts | Use the bounded trust interaction described above. `failure.claude.trust_prompt` |
| Claude Code | `account_quota` | Structured `api_error: usage_limit_reached`, with optional reset metadata | Keep the existing account-restriction behavior. |
| Codex | `account_mode` | ChatGPT authentication required in the quota probe | Explain that the quota query requires a ChatGPT login. `failure.codex.account_mode` |
| Codex | `signed_out` | Isolated CLI login-status output, HTTP 401, or expired-token wording | Block and ask the operator to run `codex login`. `failure.codex.signed_out` |
| Codex | `account_quota` | Usage-limit wording or structured usage-limit code and reset fields | Use the reviewed fallback or reset as above. |
| OpenCode | `signed_out` | HTTP 401 or the provider's unauthorized call error | Block and ask the operator to reconnect the provider through `/connect`. `failure.opencode.signed_out` |
| OpenCode | `unreachable` | Configured number of consecutive transport retry events | Stop the CLI's own retry loop and apply the shared transport policy. |
| OpenCode | `account_quota`, `spend_cap`, `rate_limit` | The first retry event whose error is a quota, spend-cap or rate limit | Stop the CLI's own retry loop at once and apply the shared quota policy (fallback, or wait for the reset). |
| Custom | Profile-defined | `agent_settings.x-failures`; optional stage, text fragments, or HTTP statuses | The chosen kind uses the shared policy and message. |

Structured error and status fields take precedence over free text. In free text, quota and spend-cap wording wins over capacity wording, so an exhausted account goes straight to the fallback instead of the coordinator's capacity retries (#1218). A reset can be a Unix timestamp, seconds until retry, or an ISO timestamp with an explicit offset. A clock time alone has no reliable date or zone.

The Codex signed-out string was captured with `codex login status` in an isolated configuration. The expired-token and usage-limit examples follow the [Codex auth implementation](https://github.com/openai/codex/blob/main/codex-rs/login/src/auth/manager.rs) and a [CLI usage-limit report](https://github.com/openai/codex/issues/44217). The OpenCode HTTP 401 fixture follows an [OpenCode CLI report](https://github.com/anomalyco/opencode/issues/21737).
