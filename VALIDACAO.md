# Roteiro de validação - próxima sessão

Estado na entrega de 18/12/2026: GUI no estilo G HUB (grade inicial, trilho,
renders oficiais, tipografia com pesos reais), EQ da saída aplicado no
PipeWire (`hidra-eq.sink` com bandas neutras) e instalador Arch gerado.
O que segue não foi verificado com olhos/ouvidos humanos.

## 1. Visual x mockup A

Referência: `CraftAnything/.argus/mockups/hidra-janela-principal.html`
(variação A - Dark Mode OLED), aprovada em 17/12/2026.

- [ ] Barra superior: marca "Hid"+"ra" em duas cores, botão Atualizar,
      status à direita e separador embaixo.
- [ ] Sidebar fixa de 292px, fundo `#050505`, título DISPOSITIVOS em caixa
      alta, card com nome/meta/bateria (valor em branco) e selecionado com
      barra azul + borda.
- [ ] Cabeçalho do dispositivo: nome 18px em negrito e chips do tipo,
      HID++, firmware e hidraw.
- [ ] Abas como controle segmentado (opção ativa em branco, texto preto).
- [ ] Cards de largura cheia, título em caixa alta 11px e corpo 13px.
- [ ] Bateria: número 36px em negrito + barra de 8px na mesma linha.
- [ ] Grade inicial: card com render oficial, tipo, bateria e seta; trilho
      de 56px com o ícone ativo em quadrado azul.
- [ ] Contraste do texto apagado (`#9A9A9A`) sobre preto (~7,5:1) e sobre
      `#0C0C0C` (~6,9:1); botão primário branco sobre `#0066CC` (~5,6:1).
- [x] Janela redimensionada: validado em 760px (grade com 2 cards cabe; o
      cabeçalho do detalhe esconde a arte abaixo de 400px de área central).
      Falta conferir a largura grande de novo (a captura pegou outra janela).

Como capturar a janela para comparar:

```sh
cargo run & sleep 12
spectacle -b -n -a -o /tmp/opencode/hidra.png
```

## 2. Validação do sistema

- [ ] EQ: `wpctl status` mostra `Hidra Equalizador` como saída padrão;
      ajustar bandas no app e Aplicar; desligar o EQ deve restaurar a saída
      anterior (`saida_anterior` no config.toml).
- [ ] EQ sobrevive a reboot (o `50-hidra-eq.conf` é lido na subida) e a
      `hidra-eq.sink` reaparece.
- [ ] Bateria: reconectar o G535 e ver se o ADC volta a responder; com o
      link ocupado a última leitura deve persistir em vez de sumir.
- [ ] DPI e polling: aplicar no G305 e conferir se o valor persiste ao
      reabrir o app.
- [ ] Macros e remapeamento com o mouse real em jogo (nada testado ainda).
- [ ] Sidetone do G535: mover e conferir no fone.

## 3. Instalador Arch (CachyOS)

```sh
cd packaging/arch && makepkg -f
sudo pacman -U hidra-0.1.0-1-x86_64.pkg.tar.zst
```

- [ ] Abre pelo menu de aplicativos com o ícone certo.
- [ ] `99-hidra.rules` dá acesso a hidraw/uinput sem root numa máquina sem
      ACL de uaccess (nesta já existia).
- [ ] Remover sem deixar lixo: `sudo pacman -R hidra`.

## 4. Pendências conhecidas

Ver `PENDENCIAS.md`. Em resumo: ADC/sidetone do G535 intermitentes no link
sem fio, botões onboard do G305 não confirmados, sem opção de desligar
animações e sem EQ na entrada (microfone).
