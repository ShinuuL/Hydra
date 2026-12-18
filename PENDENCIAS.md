# Pendências

- [x] Tema OLED (Dark Mode) com animações e ilustração vetorial do dispositivo
- [ ] Trocar taxa de polling pelo perfil onboard (0x8100) no G305
- [ ] DPI via perfil onboard para o valor ativo ser o que persiste
- [ ] Confirmar os botões onboard do G305 (0x1B04 respondeu contagem 0)
- [ ] Regra udev própria no empacotamento (hidraw + uinput)
- [x] Ícone do app e pacote Arch (packaging/arch, makepkg gera o .pkg.tar.zst)
- [ ] AppImage (ou outro formato além do Arch)
- [ ] Testar remapeamento com o mouse real em jogo
- [ ] Equalizador/mic do headset (0x8300 só tem sidetone exposto)
- [x] Equalizador do sistema na aba Áudio (filter-chain gerado em pipewire.conf.d, validado numa instância isolada)
- [x] EQ aplicado no sistema: hidra-eq.sink é a saída padrão, bandas neutras
- [ ] Ajustar as bandas de ouvido no app (cada Aplicar reinicia o áudio ~1 s)
- [ ] EQ na entrada (microfone) além da saída
- [ ] Opção para desligar animações
- [ ] GUI conferida visualmente pelo usuário (só houve smoke test sem crash)
