# [XS] Roll out Fleet 0.2.0 and the worker without E-Stop

## Goal

Finish the rollout of [Fleet's E-Stop removal](https://github.com/moq-dev/demos/pull/148). Keep the old worker running until both the npm package and the gallery viewer are updated. The 0.1.0 viewer requires `lease.estopped` and can send `estop` heartbeats. The 0.2.0 viewer accepts both versions of the status snapshot.

## Waiting

- Maintainer (action): After merge, publish `@moq/demo-fleet@0.2.0` and verify it with `npm view @moq/demo-fleet@0.2.0 version`. Then confirm the merge's `Deploy Gallery` run succeeded for demo.moq.dev. Only then [update the worker and simulator on nixos](../../fleet/README.md#update-nixos) and verify with `just fleet remote-smoke https://cdn.kixel.ai/demo`.
