# @moq/demo-stage

Render a live Stage v1 scene in the browser using Three.js and [Media over QUIC](https://moq.dev).

```html
<script type="module">
  import "@moq/demo-stage/element";
</script>
<moq-stage url="https://relay.example.com/demo" broadcast="stage/bay"></moq-stage>
```

The element starts compact. Set `full` for a full-page viewer or `paused` to wait for a click. The `@moq/demo-stage/embed` entry exports the `Stage` controller, `StageRenderer`, manifest types and wire codecs for custom viewers.

The renderer draws only when the scene, the view or a video picture changes. After editing `renderer.scene` or `renderer.camera` yourself, call `renderer.invalidate()` to draw the result.

See the [embed guide](https://github.com/moq-dev/demos/blob/main/shared/ui/EMBED.md) for connection sharing and styling, and [Stage](https://github.com/moq-dev/demos/tree/main/stage) for producers and the scene format.
