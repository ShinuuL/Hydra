# Frontend (GUI)

Arquivos: `src/gui.rs`, `src/theme.rs`, `src/device_art.rs`.

## gui.rs

- `HidraApp` implementa `eframe::App` com `fn ui(&mut self, ui, frame)` (eframe 0.38).
- Layout: `Panel::top` (marca + Atualizar + status), `Panel::left` (cards de
  dispositivo), `CentralPanel` (abas Status / Mouse / Botões e macros / Áudio).
- Cards de dispositivo são pintados à mão (`device_card`) com hover animado
  (`Context::animate_value_with_time`), barra de acento no selecionado e
  `WidgetInfo` para acessibilidade.
- Barra de bateria animada em `battery_bar`.
- Drafts (`dpi_draft`, `poll_draft`, `side_draft`) são recarregados quando o
  `drafts_for` muda; após aplicar um valor ele é zerado para reler.

## theme.rs

- Paleta OLED: fundo `#000`, superfície `#0C0C0C`, borda `#1E1E1E`, acento
  `#0080FF`, texto branco, apagado `#9A9A9A`.
- `apply(ctx)` configura `Visuals`, espaçamento, `animation_time = 0.2` e
  tipografia; carrega Noto Sans / Noto Sans Mono do sistema em runtime
  (fallback para o padrão do egui).
- eframe 0.38: `ctx.set_theme(ThemePreference::Dark)` + `ctx.all_styles_mut(...)`;
  não existe mais `ctx.set_style`.
- `card()` devolve o `Frame` padrão dos cards.

## device_art.rs

- Ilustrações vetoriais originais (nada de foto da Logitech) desenhadas com o
  `Painter` do egui por tipo: mouse, headset, teclado, receptor, genérico.
- Halo pulsante atrás com seno do tempo (`ui.input(|i| i.time)`), anel do fone
  respirando. Para animar, a janela repinta a cada 33 ms.

## Mockups e decisão visual

- Mockup aprovado: `/home/shinuu/Desenvolvimento/Projetos/CraftAnything/.argus/mockups/hidra-janela-principal.html`
  (variação A - Dark Mode OLED).
- Decisão registrada em `DESIGN.md` na raiz.
- O usuário achou a tela implementada "esquisita" (2026-12-17). Próxima sessão:
  refinar o visual. Alternativa levantada: trocar egui por webview
  (HTML/CSS em wry ou tauri) - fica mais perto do G HUB (Electron), porém
  adiciona stack web ao projeto.
