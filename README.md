# Hidra

Central de periféricos Logitech para Linux, em Rust puro (GUI egui), falando HID++ 2.0
direto pelo hidraw - sem G HUB, sem Wine, sem daemon proprietário.

Substitui o essencial do G HUB no Linux:

- **Status e bateria** de mouse, headset e receptor Lightspeed (percentual, mV, firmware, protocolo)
- **Mouse**: DPI (leitura/escrita, faixa e passo do sensor) e taxa de polling (leitura)
- **Áudio do headset**: sidetone (retorno do microfone) via HID++
- **Volume/mudo** do sistema e do microfone pelo PipeWire (`wpctl`)
- **Botões e macros**: gravação/reprodução de macros e remapeamento de botões via evdev/uinput
- **Receptor**: enumera os dispositivos pareados nos índices 1-6

## Uso

```sh
cargo build --release
./target/release/hidra          # janela
./target/release/hidra --probe   # lista os dispositivos HID++ no terminal
```

`--probe` é a forma de conferir sem GUI. `HIDRA_DEBUG=1` junto de `--probe` imprime
as respostas cruas de cada feature (calibração de protocolo).

## Permissões

Os nós `/dev/hidraw*` da Logitech têm ACL do `uaccess` (o seu usuário logado já
acessa). Para o remapeamento de botões, `/dev/uinput` também precisa de acesso do
usuário. Fora do desktop, uma regra udev própria resolve:

```
SUBSYSTEM=="hidraw", ATTRS{idVendor}=="046d", TAG+="uaccess"
KERNEL=="uinput", TAG+="uaccess"
```

## Configuração

Macros e regras de remapeamento ficam em `~/.config/hidra/config.toml`.

## Notas de protocolo (aprendidas no hardware real)

- HID++ 2.0 exige **relatório longo** (0x11, 20 bytes) no hidraw; curto é recusado.
- Respostas são casadas por *software id*; sem drenar a fila antes de cada pedido uma
  resposta atrasada é lida como se fosse do pedido seguinte.
- `0x0005 DeviceName`: o parâmetro é **offset em bytes** (0, 16, 32...), não índice.
- `0x2201 AdjustableDpi`: fn0=contagem, fn1=lista (`p[0]`=eco do sensor, `0xE0xx`=passo),
  fn2=leitura (`sensor, atual, padrão`), fn3=escrita `[sensor, msb, lsb]`.
- `0x8060 ReportRate`: fn0=máscara de taxas (bit i = (i+1)*125 Hz), fn1=atual em ms,
  fn2=taxa em ms (o firmware do G305 não aceita a escrita; a taxa dele muda pelo
  perfil onboard).
- `0x1000 BatteryLevelStatus`: `[nível%, próximo nível, status]`; sem bits de carga.
- `0x1F20 AdcMeasurement`: fn0 = medição de fato (`[mV msb, lsb, unidade]`), usada pelo G535.
- Firmwares costumam aceitar a escrita mas devolver leitura velha na mesma conexão;
  a UI mostra o valor aceito e uma nova sessão confirma.

## Hardware validado

- Logitech G305 (receptor Lightspeed 046d:c53f, índice 1)
- Logitech G535 (046d:0ac4, HID++ 4.2)

## Limitações conhecidas

- Taxa de polling: só leitura no G305 (escrita não implementada no firmware).
- DPI via `0x2201` aplica no sensor; o perfil onboard pode sobrescrever o valor ativo.
- Sem RGB (fora do escopo escolhido).
