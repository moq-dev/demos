# @moq/demo-boy

Play shared Game Boy and NES sessions over [Media over QUIC](https://moq.dev). The element discovers games under the relay's `boy/game` prefix and publishes player input under `boy/viewer`.

```html
<script type="module">
  import "@moq/demo-boy/element";
</script>
<moq-boy compact url="https://relay.example.com/demo"></moq-boy>
```

Set `prefix` to change both paths or set `prefix-game` and `prefix-viewer` separately. For custom controls, import `Game`, `Gamepads` and `KEY_MAP` from `@moq/demo-boy/embed`.

See the [embed guide](https://github.com/moq-dev/demos/blob/main/shared/ui/EMBED.md) for connection sharing, themes and media hosting, and [MoQ Boy](https://github.com/moq-dev/demos/tree/main/boy) for the producer.
