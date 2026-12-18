# Backend

Arquivos: `src/hidpp.rs`, `src/worker.rs`, `src/macros.rs`, `src/audio.rs`,
`src/config.rs`.

## hidpp.rs - protocolo HID++ 2.0

- `Hidpp`: abre `/dev/hidrawN` (O_NONBLOCK), envia relatório **longo** 0x11
  (20 bytes) e espera resposta com `poll(2)` + timeout, casando por software id,
  feature e função. Erros vêm com feature `0xFF` e código no primeiro parâmetro.
- `Session`: cache de feature id → feature index, além de leitores/escritores:
  nome (`0x0005`, parâmetro = offset em bytes), firmware (`0x0003`),
  bateria (`0x1004`/`0x1000`/`0x1001`/`0x1F20`), DPI (`0x2201`),
  polling (`0x8060`), sidetone (`0x8300`), controles (`0x1B04`).
- Semânticas calibradas no hardware estão no `README.md` e na memória do Argus
  ([[hidpp-calibracao-hardware]]).

## worker.rs

- Thread única dona das sessões; recebe `Job { action, key, value }` e publica
  `Shared { devices, status, scanning }`.
- Varredura: para cada hidraw da Logitech sonda `0xff`; se o nome do nó indicar
  receptor, sonda também 1-6.
- Releitura de bateria a cada 30 s no timeout do canal.
- `--probe` usa a mesma varredura sem GUI.

## macros.rs

- `evdev` para ler e `uinput` (via evdev) para injetar.
- Gravação: captura EV_KEY com delta de tempo; reprodução: cria device virtual
  com as teclas usadas e emite com sleep.
- Remapeamento: `grab()` no dispositivo, encaminha tudo menos os botões
  mapeados (que viram teclas), e `ungrab()` ao parar.
- Flags de parada via `AtomicBool` compartilhado (`MacroState.stop_flag`).

## audio.rs e config.rs

- `wpctl` para volume/mudo do sink e da fonte padrão do PipeWire.
- Equalizador: `escrever_eq` gera `~/.config/pipewire/pipewire.conf.d/50-hidra-eq.conf`
  com um `libpipewire-module-filter-chain` (high-pass + 10 `bq_peaking` em
  `EQ_FREQS`), sink virtual `hidra-eq.sink` e `node.target` na saída real;
  `reiniciar_audio` dá `systemctl --user restart pipewire pipewire-pulse wireplumber`
  e o padrão é trocado/restaurado por `pactl`. O teste `eq_gera_filter_chain_valido`
  confere o arquivo gerado.
- Config em `~/.config/hidra/config.toml` (macros, regras de remap, último device, EQ).
