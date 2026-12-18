# Frontend (GUI)

Arquivos: `src/gui.rs`, `src/theme.rs`, `src/device_art.rs`, `src/icons.rs`.

## gui.rs

- `HidraApp` implementa `eframe::App` com `fn ui(&mut self, ui, frame)` (eframe 0.38).
- Duas telas (`View`): `Inicio` (grade de cards com nome, status, ilustração
  grande e seta; clicar abre o detalhe) e `Dispositivo` (sidebar + abas).
- Trilho de ícones no canto esquerdo (`render_rail`, 56px): Início e o
  dispositivo selecionado, o ativo num quadrado azul - imitando o rail do G HUB.
- Layout: `Panel::top` (marca "Hid"+"ra" em duas cores + Atualizar + status),
  `Panel::left` (cards de dispositivo, largura fixa 292 por `exact_size`: o
  egui persistia uma largura arrastada minúscula quando era redimensionável),
  `CentralPanel` (cabeçalho do dispositivo, abas e conteúdo).
- Cabeçalho: nome 18px + chips (tipo, HID++, firmware, hidraw) e a ilustração
  do dispositivo à direita; as abas são um controle segmentado
  (`segmented`), não texto solto.
- Cards usam o helper `card()` (largura cheia como no mockup) e
  `card_title()` para os títulos em caixa alta.
- Cards de dispositivo são pintados à mão (`device_card`) com hover animado
  (`Context::animate_value_with_time`), barra de acento no selecionado,
  borda no ativo e `WidgetInfo` para acessibilidade; o nome/meta usam um
  `LayoutJob` para misturar o rótulo apagado com a bateria em branco.
- Barra de bateria animada em `battery_bar` (8px, altura do mockup).
- DPI: usa o slider quando o dispositivo expõe faixa e passo; a lista
  `supported` do G305 só tem [200, 12000] e virava um combo de duas opções.
- Drafts (`dpi_draft`, `poll_draft`, `side_draft`) são recarregados quando o
  `drafts_for` muda; após aplicar um valor ele é zerado para reler.

## theme.rs

- Paleta OLED: fundo `#000`, superfície `#0C0C0C`, borda `#1E1E1E`, acento
  `#0080FF`, texto branco, apagado `#9A9A9A`.
- `apply(ctx)` configura `Visuals`, espaçamento, `animation_time = 0.2` e
  tipografia; carrega Noto Sans / Noto Sans Mono do sistema em runtime
  (fallback para o padrão do egui).
- O egui não tem noção de peso de fonte: Noto Sans Medium e Bold são
  registrados como famílias próprias (`familia_media()` e
  `familia_forte()`); use `.family(...)` onde precisar de hierarquia real
  (marca, nome do dispositivo, números grandes, título ativo do segmentado).
- `SIDEBAR` (#050505) é o fundo só da coluna de dispositivos; `BG` fica no resto.
- eframe 0.38: `ctx.set_theme(ThemePreference::Dark)` + `ctx.all_styles_mut(...)`;
  não existe mais `ctx.set_style`.
- `card()` devolve o `Frame` padrão dos cards.

## device_art.rs

- Ilustrações vetoriais originais (nada de foto da Logitech) desenhadas com o
  `Painter` do egui por tipo: mouse, headset, teclado, receptor, genérico.
  As silhuetas seguem o produto real (G305 visto de cima, G535 de frente) com
  beziers cúbicos amostrados em polígonos (`bezier` + `Shape::convex_polygon`).
- Contraste pensado para OLED: corpo #1B1B1B, placa #292929, contorno #4A4A4A
  e recesso #080808 - tons mais escuros somem no fundo preto.
- Halo pulsante atrás com seno do tempo (`ui.input(|i| i.time)`), anel do fone
  respirando. Para animar, a janela repinta a cada 33 ms.
- `draw_in(painter, rect, kind, t)` desenha num retângulo já alocado; a grade
  inicial usa isso em vez de criar um `Ui` filho.

## icons.rs

- Ícones vetoriais com um único estilo de traço (1.6px): `grade`, `mouse`,
  `headset`, `bateria`, `seta`. Nada de fonte de ícones ou emoji.
- Faders de áudio (`fader` em gui.rs): slider do egui com marcas de escala
  desenhadas embaixo, no estilo do painel de microfone do G HUB.

## Mockups e decisão visual

- Mockup aprovado: `/home/shinuu/Desenvolvimento/Projetos/CraftAnything/.argus/mockups/hidra-janela-principal.html`
  (variação A - Dark Mode OLED).
- Decisão registrada em `DESIGN.md` na raiz.
- O usuário achou a tela implementada "esquisita" (2026-12-17). Próxima sessão:
  refinar o visual. Alternativa levantada: trocar egui por webview
  (HTML/CSS em wry ou tauri) - fica mais perto do G HUB (Electron), porém
  adiciona stack web ao projeto.
