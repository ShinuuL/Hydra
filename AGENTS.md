# AGENTS.md - Hidra

Regras para agentes que trabalharem neste projeto.

## O que é

Hidra é uma central de periféricos Logitech para Linux em Rust puro (GUI egui),
falando HID++ 2.0 direto pelo hidraw. Substituto do essencial do G HUB: status,
bateria, DPI, polling, sidetone, volume PipeWire, macros e remapeamento.

## Comandos

- `cargo build` / `cargo run`
- `cargo run -- --probe` : lista os dispositivos HID++ no terminal (conferência sem GUI)
- `HIDRA_DEBUG=1 cargo run -- --probe` : imprime respostas cruas de cada feature
- `cargo fmt`, `cargo clippy` (os dois devem passar limpos antes de commit)
- Não há testes automatizados ainda; a verificação é o `--probe` no hardware + smoke test da janela.

## Regras

- Português do Brasil em código, comentários, UI e commits.
- Não copiar código, assets ou textos do G HUB / Solaar (GPL). Referência de
  protocolo permitida: libratbag (MIT).
- Nada de credenciais no repositório.
- Commits pequenos, em português, dizendo o porquê.
- Todo ajuste de hardware deve ser reversível e testado; não afirme que
  funciona sem ter rodado (o hardware de teste existe: G305 + G535).

## Mapa

- `Mapa/arquitetura.md` : visão geral e fluxo de dados
- `Mapa/frontend.md` : GUI egui, tema OLED, ilustrações, mockups
- `Mapa/backend.md` : HID++, worker, macros, áudio, configuração

## Estado atual (2026-12-17)

MVP funcionando no hardware: bateria, firmware, DPI (escrita confirmada),
polling (só leitura no G305), sidetone, volume, macros/remap implementados
(sem uso real ainda). Visual: estilo Dark Mode OLED escolhido; o usuário
achou a tela "esquisita" - é o foco da próxima sessão. Alternativa em
discussão: UI webview (HTML/CSS em wry/tauri) em vez de egui - decisão
ainda não tomada. Pendências em `PENDENCIAS.md`.

## Armadilhas já pagas

- egui/eframe 0.38: `App` implementa `fn ui(&mut self, ui, frame)` (não
  `update(ctx)`), painéis são `egui::Panel::left/top(...).show(ui, ...)`,
  `Frame::new()`, `Margin`/`CornerRadius` em inteiros (i8/u8), `RichText`
  não tem `letter_spacing`.
- hidraw exige relatório longo (0x11) para HID++ 2.0.
- Respostas velhas se confundem com a do pedido seguinte se a fila não for
  drenada antes de cada pedido (casar por software id + feature + função).
- Firmware aceita escrita e devolve leitura velha na mesma conexão.
