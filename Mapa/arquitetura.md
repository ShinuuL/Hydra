# Arquitetura do Hidra

```
                 ┌────────────────────────────────────────────┐
                 │ GUI (gui.rs) - janela egui, tema OLED       │
                 │  lista de devices, abas, drafts             │
                 └───────────────┬────────────────────────────┘
                                 │ Job (mpsc)         Shared (Arc<Mutex>)
                                 ▼                            ▲
                 ┌────────────────────────────────────────────┐
                 │ Worker (worker.rs) - thread HID            │
                 │  varredura hidraw, sessões, aplica ajustes  │
                 └───────────────┬────────────────────────────┘
                                 ▼
                 ┌────────────────────────────────────────────┐
                 │ HID++ 2.0 (hidpp.rs) - protocolo no hidraw  │
                 └───────────────┬────────────────────────────┘
                                 ▼
                    G305 via receptor Lightspeed / G535

   Paralelo: macro-engine (macros.rs) - evdev/uinput: grava, toca e remapeia
   Auxiliares: audio.rs (wpctl), config.rs (~/.config/hidra/config.toml),
               theme.rs (visual), device_art.rs (ilustrações vetoriais)
```

## Fluxo de dados

1. `main.rs` sobe o worker HID e a engine de macros, cada um com seu canal.
2. O worker escaneia `/sys/class/hidraw` (só vendor 046d), abre cada nó,
   sonda índices (`0xff` e, em receptor, 1-6) e guarda um `Session` HID++ por
   dispositivo encontrado.
3. A GUI lê um retrato (`Shared`) a cada frame e envia `Job` para escrever
   ajustes; repinta a 30 fps para as animações.
4. A engine de macros lê dispositivos de entrada via evdev e injeta via
   uinput; o estado dela é outro `Arc<Mutex>`.

## Princípios

- GUI nunca faz I/O de hardware bloqueante; isso é do worker.
- O protocolo é isolado em `hidpp.rs` (sem dependência de egui).
- Nada de asset de terceiro: ilustrações desenhadas em código.
