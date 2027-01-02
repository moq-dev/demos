# @moq/demo-fleet

Monitor a simulated fleet and take control of an agent over [Media over QUIC](https://moq.dev).

```html
<script type="module">
  import "@moq/demo-fleet/element";
</script>
<moq-fleet compact url="https://relay.example.com/demo"></moq-fleet>
```

The element watches `fleet/status` and uses `viewer/fleet` for viewer broadcasts. Override these paths with `status` and `viewer-prefix`. For custom controls, import `FleetController`, `FleetControl`, `mapKeyboard` and `mapGamepad` from `@moq/demo-fleet/embed`.

Use the track buttons or **Layers** menu to choose **RGB** or **LiDAR**. Choose **LiDAR overlay** on an RGB vehicle to project matching returns onto the video. Both LiDAR modes show the sweep on the yard map. **Path/Radar** adds the planned route to the map and a proximity ring to both views. The top of the stage ring points forward. Amber means under 6 m and red means under 3 m from the vehicle centre. Taking control hides the autonomous route. Each toggle shows its own payload rate in kbps.

Camera-free robots open directly in the WebGL2 view. Drag to orbit, scroll to zoom, and choose **Chase** to reset. The color button cycles through depth, intensity and surface class. Driving controls stay active in either view.

The yard map includes its aerial image in the element bundle. It needs no image requests or changes to the host's content security policy. The vector map works on its own while the aerial decodes or if decoding fails.

See the [embed guide](https://github.com/moq-dev/demos/blob/main/shared/ui/EMBED.md) for connection sharing and styling, and [Fleet](https://github.com/moq-dev/demos/tree/main/fleet) for the simulation.
