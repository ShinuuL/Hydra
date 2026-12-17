# Design do Hidra

## Estilo visual

- **Estilo**: Dark Mode (OLED) · slug `dark-mode-oled` (catálogo uistyleguide.com)
- **Data da decisão**: 2026-12-17
- **Mockup de referência**: variação A de `hidra-janela-principal.html` em
  `/home/shinuu/Desenvolvimento/Projetos/CraftAnything/.argus/mockups/`
- **Pedido do usuário**: OLED "com animações e mostrando a imagem do dispositivo
  igual ao G HUB"

## Paleta

| Papel | Hex |
|---|---|
| fundo (OLED) | `#000000` |
| superfície de card | `#0C0C0C` |
| superfície secundária | `#121212` |
| borda | `#1E1E1E` |
| texto | `#FFFFFF` |
| texto apagado | `#9A9A9A` |
| acento | `#0080FF` |
| acento pressionado | `#0055AA` |
| bateria ok | `#30D158` |
| bateria atenção | `#FF9F0A` |
| bateria crítica | `#FF453A` |

## Efeitos

- Cards: raio 12, borda 1px `#1E1E1E`, sem sombra (OLED prefere contraste por borda).
- Botões/inputs: raio 8.
- Hover dos cards da lista: transição de fundo animada (`animate_value_with_time`, 150 ms).
- Halo pulsante atrás da ilustração do dispositivo (seno de 1,6 rad/s, ~30 fps).
- Barra de bateria com preenchimento animado (800 ms).
- Anel do fone "respirando" acompanha a mesma animação do halo.

## Tipografia

- UI: Noto Sans do sistema (`/usr/share/fonts/noto/NotoSans-Regular.ttf`) carregada em
  runtime; sem ela, cai para Cantarell e depois para a fonte padrão do egui.
- Mono: Noto Sans Mono do sistema.
- Corpo 13,5; títulos 16-20; rótulos técnicos 10-11 em caixa alta.

## Ilustrações do dispositivo

Fotos da Logitech não podem ser usadas (copyright). O Hidra desenha o mouse, o
headset, o teclado, o receptor e o genérico com primitivas vetoriais do egui
(`device_art.rs`), o que dá animação e escala sem nenhum asset de terceiro.

## Adaptações em relação ao estilo de referência

- Mantive o preto puro do OLED, mas com apenas um acento (azul) em vez da paleta
  arco-íris da demonstração do site - menos ruído em app de ferramenta.
- Cantos 10-12 em vez de 16+: a janela tem muita informação densa (DPI, polling,
  features) e cantos menores mantêm o ar técnico.
- `prefers-reduced-motion` não tem equivalente no egui; a animação é contínua e
  leve (30 fps, só quando a janela está visível). Se incomodar, desligamos com
  uma opção na configuração.
