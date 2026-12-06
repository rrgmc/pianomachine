# O que a tela do PianoMachine diz, em português do Brasil. Veja `src/words.rs` e `en.ftl`.

## A moldura: a linha do título e a barra de baixo

frame-songs = Músicas
frame-parts = Partes
frame-lanes = Pistas
frame-every = Todas as partes
frame-practice = Prática
frame-view = Exibição
frame-settings = Configurações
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

## O navegador de músicas

browser-search-hint = Digite para buscar
browser-unplayable = Não toca
browser-unplayable-why = Não toca: { $problem }
browser-back = Voltar à música
browser-open-file = Abrir um arquivo
browser-folders = Pasta
browser-install = Instalar
browser-all = Todas
browser-recent = Recentes
browser-column-title = Título
browser-column-artist = Artista
browser-column-play = Tocar
browser-column-sing = Cantar
browser-column-length = Duração
browser-column-parts = Partes
# Quão bem a música serve para tocar junto, e a letra para cantar junto, cada uma de 10.
browser-score-play = Tocar { $play }
browser-score-sing = Cantar { $sing }
browser-score-both = Tocar { $play } · Cantar { $sing }
browser-parts = { $count ->
    [one] 1 parte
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
panel-lyrics = Letra
panel-lyrics-two-lines = Letra em duas linhas
panel-lyrics-two-lines-hint = Cada verso em sua linha acima das notas
panel-chords = Acordes sobre a letra
panel-note-names = Nomes das notas
panel-repeated-names = Nomear notas repetidas
panel-auto-fit = Ajustar o teclado
panel-auto-fit-hint = À seção sendo tocada
panel-colors = Cores
panel-soft-colors = Cores mais suaves
panel-soft-colors-hint = Cada cor de nota com 45% do brilho
panel-note-strength = Força das notas
panel-note-strength-hint = Triângulo na forte, clara na fraca
panel-dim-sounding = Escurecer notas tocadas
panel-dim-sounding-hint = Escurecem ao tocar; as próximas se destacam
panel-chord-note-colors = Teclas dos acordes nas cores das notas
panel-chord-note-colors-hint = Na pista de acordes, em vez de azul
panel-chord-bass = Baixo dos acordes
panel-chord-bass-hint = O baixo do acorde com barra, embaixo
panel-drum-tracks = Pads de bateria
panel-drum-tracks-hint = A fila de pads sempre, não só sob a grade de todas as partes
panel-lane = Pista { $lane }
panel-beat-lines = Linhas de tempo
panel-hit-line = Linha de toque
panel-hit-line-hint = Toque quando a nota cruza a linha
panel-every-grid = Todas as partes em grade
panel-grid = Grade
panel-grid-row = Linha { $row }
panel-grid-even = Iguais
panel-grid-equal = Quadros iguais
panel-grid-speed = Quadros e linhas na velocidade normal
panel-grid-speed-hint = As notas caem como numa pista; cada um mostra menos à frente
panel-seek-timeline = Linha do tempo sob a barra
panel-seek-timeline-hint = Gráfico combinado das partes nas pistas
panel-every-grid-hint = Um quadro por tipo de instrumento (Shift+A)
panel-roll-chords = Acordes nas pistas
panel-roll-chords-off = Nenhum
panel-roll-chords-chart = Cifra
panel-roll-chords-detected = Detectados
panel-roll-chords-struck = Tocados
panel-last-chord = Nomear o último acorde tocado
panel-played-chord = Nomear o acorde que você toca
panel-played-chord-hint = Os acordes seguros no instrumento MIDI, à esquerda e à direita da divisão
panel-chord-split = Mão esquerda abaixo de
panel-chord-split-hint = Teclas abaixo desta nomeiam o acorde esquerdo; desta em diante, o direito
panel-input-keyboard = Mostrar o seu teclado
panel-input-keyboard-hint = Todas as teclas do seu instrumento, no pé da tela
panel-input-size = O seu teclado
panel-input-size-hint = Quantas teclas ele tem, e onde começam
panel-bank = Banco de sons
panel-bluetooth = MIDI por Bluetooth
panel-bluetooth-hint = Pareie um teclado; depois ele aparece em saída e entrada MIDI
panel-bluetooth-connect = Parear…
panel-bank-choose = Escolher…
panel-bank-default = Padrão
panel-bank-download = Baixar
panel-note-timing = Tempo das notas
panel-note-timing-hint = Atrase se a nota vem antes
panel-note-timing-value = { $ms } ms
panel-midi-out = Saída MIDI
panel-midi-in = Entrada MIDI
panel-midi-level = Nível MIDI
panel-midi-level-hint = Quão alto a música é enviada ao dispositivo
panel-midi-builtin = O som embutido
panel-midi-none = Nenhuma
panel-change = Mudar
panel-channels = Canais ouvidos
panel-channels-all = Todos
panel-thru = MIDI thru
panel-thru-hint = Tocar o que chega
panel-thin = Reduzir
panel-thin-hint = Menos mensagens, para uma conexão lenta
panel-language = Idioma
panel-instrument-names = Nomes dos instrumentos
panel-names-translated = Traduzidos
panel-names-original = Originais
panel-views-folder = Pasta das vistas
panel-api = Tocar de fora
panel-api-hint = Deixa o Package Builder tocar aqui
panel-views-folder-none = As vistas não são guardadas nesta execução
panel-screen-on = Manter a tela ligada
panel-screen-on-never = Nunca
panel-screen-on-playing = Enquanto uma música toca
panel-screen-on-always = Sempre

## The Parts panel.
parts-lyrics = Letra
parts-lyrics-default = Padrão
parts-role-play = Tocar
parts-role-shown = Ver
parts-role-heard = Ouvir
parts-role-off = Nada
parts-by-channel = Por canal
parts-by-channel-hint = Uma parte por canal MIDI
parts-reset = Recomeçar
parts-reset-sure = Certeza?
parts-rotate = Girar
parts-color-default = Padrão

## The Lanes panel.
lanes-empty = Nenhuma parte
# O que uma pista mostra, no botão do seu cartão: as notas das suas partes, ou acordes nas
# suas teclas, da cifra da música ou detectados das suas partes.
lanes-type-notes = Notas
lanes-type-chart = Cifra
lanes-type-parts = Acordes
lanes-bass-auto = Baixo: auto
lanes-bass-on = Baixo: sim
lanes-bass-off = Baixo: não
lanes-instrument-keys = Teclado
lanes-instrument-guitar = Violão
lanes-instrument-ukulele = Ukulele
