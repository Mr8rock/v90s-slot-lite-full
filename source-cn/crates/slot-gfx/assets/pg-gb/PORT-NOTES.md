# PG GB port

Original: Gameboy Classic Shader v0.2.2, Harlequin (2013), GPL-3.0-or-later. Sources, hashes and resource URLs are in UPSTREAM.json. PG user presets supply the mono/green parameters and the ODIN3 viewport configuration.

Six rendering stages: dot-matrix + seven original frame history textures; neighbour alpha blending; horizontal shadow blur; vertical shadow blur; palette/background/shadow composite; linear final blit. Uniform palette colours equal upstream PNG samples. The upstream 32x32 backgrounds are constant 128 grey. The user's tmp.png has alpha zero everywhere, so its pass-5 border blend is an identity.

The output is adapted to a full 160x144 GB picture at a logical 3x working size, retaining Slot's picture ratio controls. The fixed ODIN3 viewport and its 16:9 GB.png overlay are retained as reference inputs, not forced over Slot's existing selectable bezels. The source and adapted shader equations are included. Hardware FPS is unverified.
