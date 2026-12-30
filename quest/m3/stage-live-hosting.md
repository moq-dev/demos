# [XS] Deploy the live CPU-only MuJoCo Stage producer

## Goal

Finish the external deployment of the pinned `moq-stage-mujoco` image for
`stage/bay` on approved cloud CPU infrastructure and confirm that the public
`<moq-stage>` embed can use the live producer.

All buildable work is complete in the implementation PR. The remaining step
requires cloud and relay credentials that are not available in this checkout.

## Waiting

- Maintainer (action): deploy the immutable `moq-stage-mujoco` image from this
  PR to Azure Container Apps, an Azure VM, or Cloudflare Containers, bind a
  demo-project JWT with only `publish` on `stage/bay` and its wrist track plus
  `subscribe` on `viewer/stage/bay/*`, run `just stage-remote-smoke
  https://<stage-viewer>/`, and update [moq-dev/moq.dev#460](https://github.com/moq-dev/moq.dev/issues/460)
  with the live viewer URL. Check: the remote smoke passes for `stage/bay`,
  coarse-to-fine GLB/SPZ, wrist video, lease claim/release, and shadow-root
  landmark parity, and the hosting runbook records the image digest and
  rollback result. Parked: cloud provisioning and JWT credentials are
  unavailable from this host.

## Related

- [Prepare active embed packages and @moq/demo-ui for npm publishing](/quest/m2/npm-embed-packaging.md)
- [moq-dev/moq.dev#460](https://github.com/moq-dev/moq.dev/issues/460)
