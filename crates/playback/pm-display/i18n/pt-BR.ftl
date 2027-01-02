# O que a tela do PianoMachine diz, em português do Brasil. Veja `src/words.rs` e `en.ftl`.

## A moldura: a linha do título e a barra de baixo

frame-songs = Músicas
frame-parts = Partes
frame-lanes = Pistas
frame-every = Todas as partes
frame-band = Faixa de partes
frame-practice = Prática
frame-view = Exibição
frame-settings = Configurações
frame-views = Visões
frame-speed = { $percent }%
frame-loop = Repetir
frame-loop-from = Repetir { $from }-
frame-loop-span = Repetir { $from }-{ $to }

## A lista de partes


## Uma pista estreita demais

screen-too-narrow-long = Estreita demais: alargue a janela
screen-too-narrow-short = Estreita demais
screen-no-chords-long = Sem acordes: as partes tocam notas soltas
screen-no-chords-short = Sem acordes

## A pista própria que Mostrar todas acrescenta, à esquerda das outras

screen-every-lane = Todas as partes

## Arrange, on the Stage: the bar across its top while the lanes are arranged

screen-arrange-hint = Arraste uma pista até a borda de outra, ou até o meio dela para trocar as duas
screen-arrange-shapes = Formatos
screen-arrange-done = Pronto

## The name over each box of the grid that shows every part, by kind of instrument

screen-grid-keys = Teclas
screen-grid-mallets = Percussão melódica
screen-grid-guitar = Violões e guitarras
screen-grid-bass = Baixo
screen-grid-strings = Cordas
screen-grid-voice = Vozes
screen-grid-brass = Metais
screen-grid-winds = Sopros
screen-grid-synth = Sintetizadores
screen-grid-drums = Bateria
screen-grid-effects = Efeitos

## Os esquemas de cores

scheme-pitch-label = Nota
scheme-part-label = Parte
scheme-octave-label = Oitava
scheme-pitch-name = por nota
scheme-part-name = por parte
scheme-octave-name = por oitava

## As pistas de bateria

drum-hi-hat = Chimbal
drum-pedal-hat = Chimbal (pedal)
drum-open-hat = Chimbal aberto
drum-side-stick = Aro
drum-snare = Caixa
drum-clap = Palmas
drum-kick = Bumbo
drum-high-tom = Tom agudo
drum-mid-tom = Tom médio
drum-floor-tom = Surdo
drum-toms = Tons
drum-crash = Ataque
drum-ride = Condução
drum-cymbals = Pratos
drum-other = Outros

## O rodapé da folha de teclas

help-more = (continua)
help-footer = H ou Esc: fechar
help-footer-pages = Página { $page } de { $pages }    Esquerda/Direita ou um clique: mais    H ou Esc: fechar
help-colors-title = Cores das notas
help-colors-in-use = em uso
help-colors-pitch = Cada tecla com sua cor em todas as oitavas, o sustenido mais escuro que a tecla abaixo
help-colors-part = Por tipo de instrumento; a segunda parte de um tipo usa o tom seguinte
help-colors-octave = Cada oitava com sua cor, do Dó escuro ao Si claro
help-colors-chords = Acordes, nas pistas e sobre a letra
help-colors-footer = Um clique ou Esc: fechar

## O navegador de músicas

browser-search-hint = Digite para buscar
browser-unplayable = Não toca
browser-unplayable-why = Não toca: { $problem }
browser-back = Voltar à música
browser-open-file = Abrir um arquivo
browser-folders = Pasta
browser-install = Instalar
browser-samples = Adicionar músicas de exemplo
browser-page = Pelo celular
browser-remote = Controle remoto
browser-leave = Sair
browser-all = Todas
browser-recent = Recentes
browser-packages = Pacotes
browser-favorites = Favoritas
browser-column-title = Título
browser-column-artist = Artista
browser-column-play = Tocar
browser-column-sing = Cantar
browser-column-chords = Acordes
browser-column-length = Duração
browser-column-parts = Partes
# Quão bem a música serve para tocar junto, e a letra para cantar junto, cada uma de 10.
browser-score-play = Tocar { $play }
browser-score-sing = Cantar { $sing }
browser-score-both = Tocar { $play } · Cantar { $sing }
# How good a chord sheet of the song would be, out of 10.
browser-score-chords = Acordes { $chords }
browser-parts = { $count ->
    [0] { $count } partes
    [one] { $count } parte
   *[other] { $count } partes
}

## Fontes

font-ttf-failed = Sem fontes: o SDL_ttf falhou: { $error }
font-none = Nenhuma fonte do sistema encontrada; o texto é desenhado numa fonte simples

## The side panels: Practice, View and Settings.
panel-speed = Velocidade
panel-speed-hint = Mais lento para aprender
panel-transpose = Transpor
panel-transpose-hint = Em semitons
panel-wait = Esperar por mim
panel-wait-hint = Para em cada nota da pista de espera até você tocá-la
panel-wait-no-input = Precisa de uma entrada MIDI
panel-wait-octaves = Oitavas
panel-wait-octaves-hint = Onde uma nota pode ser tocada para a música seguir
panel-wait-octaves-exact = A sua
panel-wait-octaves-near = ±1 oitava
panel-wait-octaves-any = Qualquer
panel-wait-lane = Esperar na
panel-wait-lane-hint = A pista cujas notas a música espera
panel-wait-both = As duas mãos
panel-wait-both-hint = Espera em duas pistas, uma para cada mão
panel-wait-second = E na
panel-wait-second-hint = A pista da outra mão
panel-wait-chord = Tempo do acorde
panel-wait-chord-hint = Quanto tempo você tem entre as teclas de um acorde
panel-wait-chord-quick = 1 s
panel-wait-chord-steady = 2 s
panel-wait-chord-slow = 3 s
panel-wait-doubles = Notas dobradas
panel-wait-doubles-hint = Quais teclas uma nota pede quando um acorde a tem em mais de uma oitava
panel-wait-doubles-all = Todas
panel-wait-doubles-no-bass = Sem baixo
panel-wait-doubles-one = Uma
panel-metronome = Metrônomo
panel-count-in = Contagem
panel-count-in-hint = Um compasso de cliques antes de tocar
panel-click-volume = Volume do clique
panel-loop = Repetição
panel-loop-none = Repetir parte da música
panel-loop-from = De { $from }, esperando o fim
panel-loop-span = { $from } a { $to }
panel-loop-start = Começar aqui
panel-loop-end = Terminar aqui
panel-loop-clear = Limpar

# As seções do painel Exibição: o nome de cada título, e o que ela tem embaixo.
panel-section-lyrics = Letra
panel-section-lyrics-hint = As palavras, e os acordes sobre elas
panel-section-notes = Notas que caem
panel-section-notes-hint = Nomes, cores e como são desenhadas
panel-section-chords = Acordes
panel-section-chords-hint = Nomeados nas pistas, e como você os toca
panel-section-keyboard = Teclado
panel-section-keyboard-hint = As teclas onde as notas caem
panel-section-lanes = Pistas e grade
panel-section-lanes-hint = Linhas-guia, a grade, os pads de bateria
panel-lyrics = Mostrar a letra
panel-lyrics-position = Posição da letra
panel-lyrics-top = Topo
panel-lyrics-bottom = Rodapé
panel-lyrics-two-lines = Duas linhas acima das notas
panel-lyrics-two-lines-hint = Uma sobre a outra, não lado a lado
panel-sheet-size = Letras da folha de cifras
panel-sheet-size-hint = As grandes encolhem quando as linhas da música não cabem
panel-sheet-size-small = Pequenas
panel-sheet-size-medium = Médias
panel-sheet-size-large = Grandes
panel-chords = Acordes sobre a letra
panel-chords-hint = Da cifra da música, ou da sua parte dos acordes
panel-chords-off = Nenhum
panel-chords-chart = Cifra
panel-chords-part = Parte dos acordes
panel-note-names = Nomes das notas
panel-note-names-hint = Escritos em cada nota que cai
panel-repeated-names = Nomear notas repetidas
panel-repeated-names-hint = Não só a primeira da sequência
panel-auto-fit = Ajustar ao que toca
panel-auto-fit-hint = Só as teclas da seção que toca
panel-colors = Cor por
panel-soft-colors = Cores mais suaves
panel-soft-colors-hint = Cada cor de nota com 45% do brilho
panel-note-strength = Força das notas
panel-note-strength-hint = Fortes marcadas, fracas mais claras
panel-dim-sounding = Escurecer notas tocadas
panel-dim-sounding-hint = Para as próximas se destacarem
panel-bends = Mostrar bends
panel-bends-hint = A tecla para onde a nota se curva ganha uma nota própria, com uma seta
panel-bend-join = Unir notas curvadas
panel-bend-join-hint = Uma curva para a tecla vizinha vira uma caixa, cortada na diagonal
panel-color-guide = Guia de cores
panel-color-guide-hint = O que cada cor de nota quer dizer
panel-color-guide-open = Mostrar
panel-chord-note-colors = Acordes nas cores das notas
panel-chord-note-colors-hint = Como as notas são coloridas, em vez de azul
panel-staff-note-colors = Notas da pauta nas cores das notas
panel-staff-note-colors-hint = Na pista de pauta, em vez de azul
panel-neck-names = Nomes das notas no braço
panel-neck-names-hint = Nos pontos da pista de violão ou ukulele
panel-staff-names = Nomes das notas na pauta
panel-staff-names-hint = Ao lado das notas da pista de pauta
panel-chord-bass = Baixo do acorde com barra
panel-chord-bass-hint = Tecla do baixo, na pista de acordes
panel-chord-name-colors = Nomes de acordes na cor da tônica
panel-chord-name-colors-hint = Na pista de nomes de acordes, em vez de azul
panel-drum-tracks = Pads de bateria sempre
panel-drum-tracks-hint = No pé da tela, não só sob a grade
panel-beat-lines = Linhas de tempo
panel-beat-lines-hint = Uma linha a cada tempo e compasso
panel-hit-line = Linha de toque
panel-hit-line-hint = Toque quando a nota cruza a linha
panel-staff-durations = Figuras rítmicas na pauta
panel-staff-durations-hint = As notas da pista de pauta como mínimas, semínimas, colcheias…, não linhas
panel-staff-line = Linha de toque na pauta
panel-staff-line-hint = Onde, na pista de pauta, as notas são tocadas
panel-staff-line-quarter = 25%
panel-staff-line-third = 33%
panel-staff-line-half = 50%
panel-every-grid = Todas as partes em grade
panel-grid-speed = Grade na velocidade normal
panel-grid-speed-hint = Tão rápido quanto numa pista
panel-grid-drums = Bateria na grade
panel-grid-drums-hint = Um quadro com as batidas caindo
panel-seek-timeline = Linha do tempo sob a barra
panel-seek-timeline-hint = As partes nas pistas, em gráfico
panel-part-timelines = Linha do tempo das partes
panel-part-timelines-hint = Quando cada parte toca, em gráfico sob o nome no painel Partes
panel-by-channel = Partes por canal
panel-by-channel-hint = Uma parte por canal MIDI, como no arquivo
panel-every-grid-hint = Um quadro por tipo de instrumento
panel-roll-chords = Acordes nas pistas
panel-roll-chords-hint = Da cifra da música, ou achados nas suas notas
panel-roll-chords-off = Nenhum
panel-roll-chords-chart = Cifra
panel-roll-chords-part = Parte dos acordes
panel-roll-chords-detected = Detectados
panel-roll-chords-struck = Tocados
panel-last-chord = Último acorde no canto
panel-last-chord-hint = O acorde que chegou por último às teclas
panel-played-chord = Nomear o acorde que você toca
panel-played-chord-hint = Seguro no seu instrumento MIDI
panel-chord-split = Mão esquerda abaixo de
panel-chord-split-hint = As teclas abaixo desta formam o acorde da mão esquerda
panel-input-keyboard = Mostrar o seu teclado
panel-input-keyboard-hint = Todas as teclas do seu instrumento
panel-input-size = Tamanho do seu teclado
panel-input-size-hint = Quantas teclas ele tem, e onde começam

# As seções do painel Configurações.
panel-section-sound = Som
panel-section-sound-hint = O som dos instrumentos, e o tempo das notas
panel-section-midi-out = Saída MIDI
panel-section-midi-out-hint = Enviar a música a um teclado ou sintetizador
panel-section-midi-in = Entrada MIDI
panel-section-midi-in-hint = Tocar junto no seu próprio instrumento
panel-section-language = Idioma
panel-section-language-hint = As palavras que o app fala
panel-section-general = Geral
panel-section-general-hint = A tela, os arquivos e o Package Builder
panel-section-updates = Atualizações
panel-section-updates-hint = Saber de um PianoMachine mais novo
panel-section-about = Sobre
panel-section-about-hint = Licenças do que o app contém
panel-bank = Banco de sons
panel-bluetooth = MIDI por Bluetooth
panel-bluetooth-hint = Pareie um teclado; ele aparece na saída e na entrada
panel-bluetooth-connect = Parear…
panel-bank-choose = Escolher…
panel-bank-default = Padrão
panel-bank-download = Baixar
panel-note-timing = Tempo das notas
panel-note-timing-hint = Atrase se a nota vem antes; adiante para a TV
panel-note-timing-value = { $ms } ms
panel-midi-out = Dispositivo
panel-midi-in = Dispositivo
panel-midi-level = Volume enviado
panel-midi-level-hint = Quão alto é enviada
panel-midi-builtin = O som embutido
panel-midi-none = Nenhuma
panel-change = Mudar
panel-channels = Canais ouvidos
panel-channels-hint = Lidos do seu instrumento
panel-channels-all = Todos
panel-thru = MIDI thru
panel-thru-hint = O que você toca segue para a saída MIDI
panel-thin = Menos mensagens
panel-thin-hint = Para uma conexão lenta, como Bluetooth
panel-language = Idioma
panel-instrument-names = Nomes dos instrumentos
panel-names-translated = Traduzidos
panel-names-original = Originais
panel-views-folder = Pasta das vistas
panel-api = Tocar de fora
panel-api-hint = O Package Builder, ou um navegador na rede de casa
panel-api-off = Desligado
panel-api-this-device = Este aparelho
panel-api-home-network = Rede de casa
panel-api-address = Endereço e código
panel-api-show = Mostrar
panel-song-library = Biblioteca de músicas
panel-song-library-none = Nenhuma
panel-updates-auto = Procurar versões novas
panel-updates-auto-hint = No máximo uma vez por dia; nada é instalado
panel-updates-check = Versão mais nova
panel-updates-check-now = Procurar agora
panel-licenses = Licenças
panel-licenses-hint = Sons, bibliotecas e fontes
panel-licenses-open = Mostrar
panel-samples = Músicas de exemplo
panel-samples-hint = Melodias curtas para experimentar
panel-samples-remove = Remover
panel-privacy-policy = Política de privacidade
panel-privacy-policy-hint = Abre no navegador
panel-privacy-policy-open = Abrir
panel-views-folder-none = As vistas não são guardadas nesta execução
panel-screen-on = Manter a tela ligada
panel-screen-on-never = Nunca
panel-screen-on-playing = Enquanto uma música toca
panel-screen-on-always = Sempre

## The Parts panel.
parts-lyrics = Letra
parts-chords = Cifra
parts-reset = Recomeçar
parts-reset-sure = Certeza?
parts-color-default = Padrão
# A part's own switches, and its lane chip's list: the lanes, then these two.
parts-solo = Solo
parts-mute = Mudo
parts-no-lane = Sem pista
parts-new-lane = Nova pista
# The part whose chords are the song's, chosen from a list; Auto finds it.
parts-chord-part = Parte dos acordes
parts-chord-part-hint = A parte cujos acordes são os da música
parts-chord-part-auto = Automática
parts-set-chord-part = Usar como parte dos acordes

## The Lanes panel.
lanes-none = Nenhuma pista ainda. Ponha uma parte numa pista para tocá-la.
# Uma pista sem nome próprio, apagada ao lado do selo da sua letra.
lanes-unnamed = Pista
# Como se chama, sem nome próprio, a pista dedicada aos acordes da música, ao lado do selo da sua letra.
lanes-song-chords = Acordes da música
lanes-new = Nova pista
# O botão da folha compacta de Pistas ao lado de Nova pista, que abre a lista de formatos das pistas.
lanes-shape = Formato
# Os nomes dos formatos em Formatos do Arranjo e em Formato da folha compacta de Pistas, ao lado de cada desenho.
# $boxes conta as caixas de cada linha ou coluna, `2 · 1`; uma linha dividida de novo mostra as
# suas entre parênteses.
lanes-shape-whole = Palco inteiro
lanes-shape-across = Lado a lado
lanes-shape-down = Empilhadas
lanes-shape-rows = Linhas: { $boxes }
lanes-shape-columns = Colunas: { $boxes }
lanes-add-part = Pôr uma parte
lanes-swap-with = Trocar letra com
lanes-not-on = Fora das pistas
lanes-no-lane = Nenhuma pista
# Em que pista uma parte está, depois do seu nome numa lista; $letter é de A a F.
lanes-on-lane = Pista { $letter }
lanes-wait-here = Esperar nesta pista
lanes-rename = Renomear
lanes-remove = Remover a pista
lanes-remove-sure = Certeza? Remover a pista
# O menu que um clique direito numa pista do Palco abre: seu título, $letter de A a F e $name
# como o cartão da pista a chama; depois suas chaves, marcadas enquanto ligadas.
lanes-menu-heading = Pista { $letter } · { $name }
lanes-switch-i-play = Eu toco
lanes-switch-solo = Solo
lanes-summary-setting = { $setting }: { $value }
lanes-switch-hide = Esconder a pista
# As configurações de uma pista, cada uma uma linha da sua lista, e os valores que tomam.
lanes-setting-shows = Mostra
lanes-setting-from = Fonte
lanes-setting-drawn = Desenhada como
lanes-setting-bass = Baixo
lanes-setting-clef = Clave
lanes-setting-capo = Capotraste
lanes-setting-drums = Bateria
lanes-setting-simplify = Simplificar
lanes-shows-notes = Notas
lanes-shows-chords = Acordes
lanes-shows-lyrics = Letra
lanes-from-chart = Cifra
lanes-from-detected = Detectados
lanes-from-chord-part = Parte dos acordes
lanes-value-auto = Auto
lanes-value-on = Sim
lanes-value-off = Não
lanes-value-treble = Sol
lanes-value-bass = Fá
lanes-value-grand = Pauta dupla
# O capotraste de uma pista: em nenhuma casa, ou numa casa de 1 a 7. Com o tom da música
# conhecido, a casa diz também o tom das posições ali, como "3, toca em G".
lanes-capo-none = Nenhum
lanes-capo-plays-in = { $fret }, toca em { $key }
# At the foot of a lane with a capo: its fret, and what the chord held sounds as.
lanes-capo-at = Capo { $fret }
lanes-capo-sounds = soa { $chord }
lanes-drums-sounds = Cada som
lanes-drums-drums = Por peça
lanes-simplify-off = Como escrito
lanes-simplify-on = Repetições e oitavas juntas
# How a sheet of the lyrics writes its chords: as found, or as triads (G7/B as G).
lanes-simplify-sheet-off = Acordes completos
lanes-simplify-sheet-on = Sem sétimas nem baixos
# O selo de uma pista de acordes: de onde vêm, e como são desenhados.
lanes-badge-chords = { $from } · { $drawn }
# O selo de uma pista de notas desenhada sem ser no teclado.
lanes-badge-notes = Notas · { $drawn }
# A lane of lyrics drawn as a sheet: "Lyrics · Sheet".
lanes-badge-lyrics = Letra · { $drawn }
# Como uma pista de acordes é desenhada.
lanes-instrument-keys = Teclado
lanes-instrument-guitar = Violão
lanes-instrument-ukulele = Ukulele
lanes-instrument-staff = Pauta
lanes-instrument-names = Nomes
# The lyrics as a page, the chords over the words.
lanes-instrument-sheet = Folha
# The lyrics as a karaoke screen shows them, two lines at a time.
lanes-lyrics-karaoke = Karaokê

## The sheet of the lyrics

# The song's key, such as "Key: Am".
sheet-key = Tom: { $key }
# The same, worked out from the notes, as the file writes none.
sheet-key-estimated = Tom: { $key } (estimado)
# The same with a capo: $key is the key of the shapes held, $sounds the song's.
sheet-capo-key = Capo { $fret }, tom de { $key }, soa em { $sounds }
sheet-capo-key-estimated = Capo { $fret }, tom de { $key }, soa em { $sounds } (estimado)
sheet-from-chart = Acordes: da cifra da música
sheet-from-chord-part = Acordes: da parte dos acordes
# Detected from the notes, and how far they can be believed.
sheet-detected-good = Acordes: detectados, quase todos certos
sheet-detected-fair = Acordes: detectados, confira de ouvido
sheet-detected-poor = Acordes: detectados, muitos errados nesta música
# What a chord in a dimmer color is.
sheet-guesses = mais apagado = palpite
sheet-no-chords = Nenhum acorde encontrado

# The folding menu of a compact screen.
menu-songs = Músicas
menu-all = Todas as partes
menu-stage = Palco
menu-lanes = Pistas
menu-view = Visualização
menu-speed = Velocidade e repetição
menu-transpose = Transposição
menu-metronome = Metrônomo e contagem
menu-sound = MIDI e som
menu-language = Idioma
menu-updates = Atualizações
menu-about = Sobre

# A página Licenças: o que o app contém e outros fizeram, e o banco que ele baixa.
licenses-title = Licenças
licenses-about = O que este app contém e a licença de cada item, em inglês. Escolha um para ler.
licenses-bank = ColomboGMGS2 SoundFont (Vanilla) 17.11
licenses-bank-author = Autor: W.D. Tharinda Perera
licenses-bank-license = Licença declarada no arquivo: Creative Commons Atribuição-CompartilhaIgual 4.0 Internacional (CC BY-SA 4.0)
licenses-bank-address = https://creativecommons.org/licenses/by-sa/4.0/
licenses-bank-apart = Este é o banco de sons recomendado. O app não o contém: ele pode baixá-lo como um arquivo separado.
