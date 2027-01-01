# @moq/demo-fleet

Monitor a simulated fleet and take control of an agent over [Media over QUIC](https://moq.dev).

```html
<script type="module">
  import "@moq/demo-fleet/element";
</script>
<moq-fleet compact url="https://relay.example.com/demo"></moq-fleet>
```

The element watches `fleet/status` and uses `viewer/fleet` for viewer broadcasts. Override these paths with `status` and `viewer-prefix`. For custom controls, import `FleetController`, `FleetControl`, `mapKeyboard` and `mapGamepad` from `@moq/demo-fleet/embed`.

The yard map includes its aerial image in the element bundle. It needs no image requests or changes to the host's content security policy. The vector map works on its own while the aerial decodes or if decoding fails.

See the [embed guide](https://github.com/moq-dev/demos/blob/main/shared/ui/EMBED.md) for connection sharing and styling, and [Fleet](https://github.com/moq-dev/demos/tree/main/fleet) for the simulation.
