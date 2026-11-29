# crates

| Crate | Content |
|---|---|
| `studio-core` | State, actions, version check, errors. No GUI code |
| `studio-app` | Program `mspice-studio`: window, menus, about dialog (`eframe` with `wgpu`) |

```sh
cargo run --release --locked -p mspice-studio
```

| Code | Meaning |
|---|---|
| `STU001` | Invalid version text |
| `STU002` | MAJOR version is not supported |
| `STU003` | Action is not available |
| `STU004` | Program cannot start, exit code 1 |
