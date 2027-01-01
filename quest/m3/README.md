# m3: Client-rendered 3D stage streaming (local R&D)

## Goal

Keep `stage/` (`@moq/demo-stage`, MuJoCo, and stock headless Godot 4) lean and bug-free as local-only R&D while its cloud deployment (`stage/bay`, deallocated 2026-12-31) and `moq.dev` mounting (`moq-dev/moq.dev#460`) remain on hold. Cut premature cross-language CI/codec tax and fix Spark resize and idle-RAF lifecycle bugs, deferring any further Stage feature work until a compelling local-GPU scene is chosen.
