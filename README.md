# Horizon Launcher (`0.2.65`)

Clean-room Rust and Java **`26.3`** Minecraft runtime launcher designed for differential vanilla parity against an owned Microsoft account (`playhorizon.dev`).

<table>
  <tr>
  <img width="200" height="200" alt="images1" src="https://github.com/user-attachments/assets/4ba7108b-fe2e-47e8-a3de-7133fc78511a" />
<img width="1459" height="940" alt="images2" src="https://github.com/user-attachments/assets/24826178-b7d0-402d-bc23-c54079d07180" />

  </tr>
</table>

## Package & Shader Formats

| Extension | Role |
| --- | --- |
| `.hmod` / `.hnmod` | Content mods and native Rust client/title-screen extensions |
| `.hpack` | Lockfile-pinned modpacks verified against `horizon-mods` CI metadata |
| `.hshader` | Custom Vulkan and OpenGL rendering pipelines |

<p align="center">
 <img width="1600" height="480" alt="images3" src="https://github.com/user-attachments/assets/40d65de4-1784-4c52-ba6a-9db809949ebd" />
<img width="1280" height="800" alt="images4" src="https://github.com/user-attachments/assets/7de51eec-2fc9-4ea7-b652-f542fd4629a1" />
<img width="617" height="324" alt="images5" src="https://github.com/user-attachments/assets/9eb23ae3-2700-4eca-9d38-ddea3768fed9" />

</p>

## What Changed in `0.2.65`

- [x] **Bounded Asset Streaming** — Prevents unbounded memory growth when syncing large `.hpack` registries (`#16274`).
- [x] **IPv6 Peer Hosting** — Detects routable public IPv6 interfaces for direct multiplayer worlds (`#15735`).
- [x] **Safer Windows Junctions** — Invokes junction creation with `cmd` AutoRun disabled (`#15829`) and guards non-finite frame samples (`#15728`).

Check local registry configuration and IPv6 availability with the Rust helper:

```bash
cargo run -- configs/registry.toml
```

<p align="center">
<img width="1280" height="800" alt="images6" src="https://github.com/user-attachments/assets/f002482d-56fe-4d95-8e0d-0b60286c65e4" />
<img width="1280" height="640" alt="images7" src="https://github.com/user-attachments/assets/bff8ae27-6be8-49c8-806f-2e0ce63b32cb" />

