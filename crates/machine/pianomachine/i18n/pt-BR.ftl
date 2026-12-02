# O que o app PianoMachine diz, em português do Brasil. Veja `src/words.rs` e `en.ftl`.

## A folha de teclas

keys-title = Teclas
keys-section-playing = Tocando
keys-section-parts = Partes
keys-section-rolls = Rolos
keys-section-practice = Estudo
keys-section-view = Visual
keys-section-midi = MIDI
keys-play-pause = tocar / pausar
keys-seek = voltar / avançar 5 s
keys-home = ao início, ou ao A
keys-back = voltar às músicas
keys-sheet = esta folha
keys-language = idioma
keys-settings = configurações
keys-play-part = tocar uma parte
keys-mute-part = silenciá-la
keys-solo-part = solo nela
keys-pick-part = escolher uma parte
keys-play-picked = tocar a parte escolhida
keys-mute-solo-picked = silenciá-la / solo nela
keys-only-focus = tocar só a parte em foco
keys-unmute-all = tirar todo silêncio
keys-unsolo-all = tirar todo solo
keys-reset-parts = zerar as partes
keys-grouping = curadas / por canal
keys-views = as visões da música
keys-next-roll = parte para o próximo rolo
keys-new-roll = parte para um rolo novo
keys-picked-next-roll = parte escolhida, próximo rolo
keys-picked-new-roll = parte escolhida, rolo novo
keys-fewer-more-rolls = menos / mais rolos
keys-rotate-rolls = girar os rolos
keys-all-first-roll = toda parte no rolo 1
keys-name-roll = dar nome ao rolo da parte escolhida
keys-speed = mais lento / mais rápido
keys-transpose = transpor
keys-loop = início / fim da repetição
keys-clear-loop = tirar a repetição
keys-metronome = metrônomo
keys-count-in = contagem
keys-click-volume = clique mais baixo / mais alto
keys-parts-view = visual da lista de partes
keys-parts-hide = ocultar ou mostrar a lista de partes
keys-lyrics = letra
keys-note-names = nomes das notas
keys-repeated-names = nomes das notas repetidas
keys-auto-fit = teclas se ajustam ao trecho
keys-colors = cores por nota / parte
keys-part-lights = luzes das partes
keys-part-timelines = linhas do tempo das partes (lista completa)
keys-drums-always = pistas de bateria sempre
keys-instrument-names = nomes dos instrumentos traduzidos / originais
keys-next-port = próxima saída / entrada MIDI
keys-list-ports = listar as saídas / entradas
keys-thru = thru
keys-thin = enxugar para uma ligação lenta

## A lista de músicas

songs-keys = Digite para buscar  Cima/Baixo escolher  Enter tocar  Esc sair  Ctrl+L idioma
songs-count = { $shown } de { $total ->
    [one] { $total } música
   *[other] { $total } músicas
 }
songs-unplayable = ({ $count ->
    [one] { $count } não toca
   *[other] { $count } não tocam
 })
songs-back = Tab volta à música
songs-none-in = Nenhuma música ainda: ponha pacotes .pmpkg em { $folder }, ou solte aqui um arquivo MIDI ou KAR
songs-none = Nenhuma música ainda: solte aqui um arquivo MIDI ou KAR
songs-added = { $package }: { $count ->
    [one] { $count } música
   *[other] { $count } músicas
 } na lista
folder-cannot-create = Não foi possível criar { $folder }: { $error }
folder-none = Este sistema não tem pasta de dados para os pacotes

## Abrir um arquivo solto na janela

open-cannot-open = Não foi possível abrir { $name }: { $error }
open-no-folder = Não foi possível adicionar { $name }: este sistema não tem pasta de pacotes
open-no-name = Não foi possível adicionar { $name }: ele não tem nome de arquivo
open-name-taken = Não foi possível adicionar { $name }: já há outro pacote com esse nome em { $folder }; renomeie um deles
open-cannot-copy = Não foi possível adicionar { $name } a { $folder }: { $error }
songs-cannot-play = Não foi possível tocar { $name }: { $error }

## A linha de estado

status-press-space = Aperte Espaço para tocar
status-paused = Pausado
status-count-in = Contagem { $beat }
tag-speed = Velocidade { $percent }%
tag-transpose = Transpor { $signed }
tag-loop = Repetição { $from }-{ $to }
tag-loop-a = A { $at }
tag-metronome = Metrônomo
tag-no-count-in = Sem contagem
tag-click = Clique { $percent }%

## As partes e os rolos

parts-one-always = Uma parte sempre toca
parts-reset-confirm = Clique em Zerar de novo (ou aperte R) para zerar todas as partes
parts-reset = Partes zeradas
parts-curated = Partes curadas
parts-by-channel = Partes por canal
parts-cannot-switch = Não foi possível trocar as partes: { $error }
parts-loose-by-channel = As partes de um arquivo solto já são por canal
rolls-count = { $count ->
    [one] Um rolo
   *[other] { $count } rolos
 }
rolls-no-part = Não há parte { $part }
rolls-alone = A parte { $part } já está sozinha no rolo
rolls-nothing-to-rotate = Um rolo: nada para girar
rolls-at-most = No máximo { $count } rolos
rolls-at-least = Pelo menos um rolo
rolls-rotated-left = Rolos girados para a esquerda
rolls-rotated-right = Rolos girados para a direita
rolls-all-first = Toda parte no rolo 1
rolls-naming = Nome do rolo { $roll }: Enter guarda, Esc desiste

## O que uma tecla ou um botão acabou de fazer

notice-click-volume = Volume do clique { $percent }%
notice-part-lights-on = Luzes das partes ligadas
notice-part-lights-off = Luzes das partes desligadas
notice-part-timelines-on = Linhas do tempo das partes à mostra
notice-part-timelines-off = Linhas do tempo das partes ocultas
notice-drums-always = Pistas de bateria sempre à vista
notice-drums-with-part = Pistas de bateria só com uma parte de bateria tocando
notice-loop-a = A em { $at }: aperte B para fechar a repetição
notice-loop-a-first = Marque o A primeiro (A), depois o B
notice-loop-b-after-a = O B tem de vir depois do A
notice-metronome-on = Metrônomo ligado
notice-metronome-off = Metrônomo desligado
notice-count-in-on = Contagem ligada
notice-count-in-off = Contagem desligada
notice-no-lyrics = Esta música não tem letra
notice-lyrics-on = Letra ligada
notice-chords-on = Cifras sobre a letra ligadas
notice-chords-off = Cifras sobre a letra desligadas
notice-no-chords = Esta música não marca acordes
notice-roll-chords = Acordes nos rolos: { $value }
notice-beat-lines-on = Linhas dos tempos ligadas
notice-beat-lines-off = Linhas dos tempos desligadas
notice-last-chord-on = Último acorde no canto dos rolos ligado
notice-last-chord-off = Último acorde no canto dos rolos desligado
notice-lyrics-off = Letra desligada
notice-note-names-on = Nomes das notas ligados
notice-note-names-off = Nomes das notas desligados
notice-repeated-named = Notas repetidas com nome
notice-first-named = Só a primeira das notas repetidas com nome
notice-fit-section = Teclas se ajustam ao trecho tocado
notice-fit-song = Teclas se ajustam à música toda
notice-colors = Cores { $scheme }
notice-instruments-translated = Nomes dos instrumentos em português
notice-instruments-original = Nomes dos instrumentos no original, em inglês
notice-api-port-busy = Tocar de fora está desligado: a porta { $port } está em uso

## O idioma

language-title = Mostrar o PianoMachine em
language-system = Idioma do sistema: { $language }
language-chosen = O PianoMachine agora está em português
list-hint = Cima/Baixo escolher   Enter ou clique para pegar   Esc fechar

## A lista de configurações: o que se muda menos, e a pasta das visões

settings-title = Configurações
settings-line = { $setting }: { $value }
settings-hint = Enter, Direita ou clique muda   Esquerda ou clique direito volta   Esc fecha
settings-on = ligado
settings-off = desligado
settings-language = Idioma
settings-instrument-names = Nomes dos instrumentos
settings-instruments-translated = traduzidos
settings-instruments-original = em inglês
settings-note-names = Nomes das notas
settings-repeated-names = Nomear notas repetidas
settings-auto-fit = Teclas ajustadas
settings-fit-section = ao trecho tocado
settings-fit-song = à música inteira
settings-colors = Cores
settings-drum-lanes = Pistas de bateria
settings-drums-always = sempre
settings-drums-with-part = quando uma parte de bateria toca
settings-part-lights = Luzes das partes
settings-part-timelines = Linhas do tempo das partes
settings-count-in = Contagem
settings-click-volume = Volume do clique
settings-percent = { $percent }%
settings-experimental = Experimental
settings-chords = Cifras sobre a letra
settings-roll-chords = Acordes nos rolos
settings-roll-chords-chart = a cifra da música
settings-roll-chords-detected = detectados por parte
settings-roll-chords-struck = detectados por parte, onde são tocados
settings-last-chord = Último acorde no canto dos rolos
settings-beat-lines = Linhas dos tempos nos rolos

## O som e o banco SoundFont

audio-stopped = O dispositivo de áudio parou ({ $reason }); aperte Espaço para tentar de novo
audio-still-lost = Ainda sem som: { $reason }
audio-back = O som voltou
audio-lost = Sem som: { $reason }; Espaço tenta de novo
bank-none = Nenhum SoundFont definido
bank-cannot-load = Não foi possível carregar o SoundFont { $path }: { $error }
bank-bundled-failed = O { $bank } que vem junto não carregou: { $error }
bank-refused = SoundFont recusado: { $error }
bank-download-refused = { $bank } recusado: { $error }
bank-now-playing = Agora tocando com o { $bank }
bank-bundled-for-now = Tocando com o { $bank } que vem junto, por enquanto
bank-bundled-advice = Tocando com o { $bank } que vem junto; o Colombo é o recomendado: passe --soundfont BANCO.sf2 ou defina PM_SOUNDFONT
bank-next-start = O { $bank } é baixado na próxima vez que abrir; ou passe --soundfont BANCO.sf2 ou defina PM_SOUNDFONT
fetch-downloading = Baixando o { $bank }, o banco recomendado: { $percent }% de { $total } MB
fetch-loading = Carregando o { $bank }
fetch-failed = Não foi possível baixar o { $bank }: { $reason }

## Saída e entrada MIDI

midi-starts-with-audio = O MIDI começa com a saída de áudio
midi-no-devices = Nenhum dispositivo MIDI: tocando no sintetizador embutido (Shift+O lista todas as portas)
midi-builtin = Tocando no sintetizador embutido
midi-no-inputs = Nenhum dispositivo de entrada MIDI (Shift+I lista todas as portas)
midi-in-off = Entrada MIDI desligada
midi-thru-no-input = Thru ligado: escolha uma entrada MIDI com I
midi-thru-held = Thru ligado, segurado: a entrada é também a saída, que já toca as próprias teclas
midi-thru-on = Thru ligado: o que você toca soa com a música
midi-thru-off = Thru desligado
midi-thin-no-output = Enxugar ligado: escolha uma saída MIDI com O
midi-thin-on = Enxugar ligado: menos mensagens para uma ligação lenta como o Bluetooth
midi-thin-off = Enxugar desligado
midi-list-out = Tocar a música em
midi-list-out-none = Sintetizador embutido
midi-list-in = Acender as teclas tocadas em
midi-list-in-none = Nenhuma entrada MIDI
midi-out-back = A saída MIDI { $port } voltou
midi-in-back = A entrada MIDI { $port } voltou
midi-out-connected = Saída MIDI: { $port }
midi-in-connected = Entrada MIDI: { $port }
midi-out-lost = Saída MIDI { $port } perdida: tocando no sintetizador embutido até ela voltar
midi-in-lost = Entrada MIDI { $port } perdida: as teclas não acendem até ela voltar
midi-out-not-found = Saída MIDI { $port } não encontrada: tocando no sintetizador embutido até ela aparecer
midi-in-not-found = Entrada MIDI { $port } não encontrada: as teclas não acendem até ela aparecer
midi-out-failed = A saída MIDI { $port } não pode ser aberta ({ $reason }): tocando no sintetizador embutido
midi-in-failed = A entrada MIDI { $port } não pode ser aberta ({ $reason }): as teclas não acendem
tag-out-builtin = Saída: embutido
tag-out = Saída: { $port }
tag-out-missing = Saída: embutido ({ $port } ausente)
tag-in = Entrada: { $port }
tag-in-missing = Entrada: { $port } ausente
tag-channels = { $tag } can { $channels }
tag-thin = Enxuto
tag-thru = Thru
tag-thru-same = Thru (mesmo dispositivo)

## Visões das músicas: a lista, suas perguntas e o que ela diz

views-default-name = Visão
views-title = Visões desta música
views-update = Salvar as mudanças em “{ $name }”
views-save = Salvar como nova visão
views-import = Importar visões de…
views-export = Exportar todas as visões para…
views-folder = Pasta das visões: { $folder }
views-folder-none = Pasta das visões: nenhuma ainda
views-hint-rename = Digite o nome   Enter confirma   Esc cancela
views-hint-delete = Pressione Delete de novo (ou clique com o botão direito) para apagar “{ $name }”
views-hint-empty = Enter ou clique escolhe   Esc fecha
views-hint = Enter ou clique aplica   1–9 aplicam   F2 renomeia   Delete ou botão direito apaga   Esc fecha
views-moving-title = { $count ->
    [one] A pasta antiga tem visões de { $count } música
   *[other] A pasta antiga tem visões de { $count } músicas
 }
views-moving-append = Trazê-las, mantendo as visões desta pasta e somando as antigas
views-moving-overwrite = Trazê-las, substituindo as visões desta pasta onde forem diferentes
views-moving-leave = Deixá-las na pasta antiga
views-moving-hint = { $count ->
    [one] { $count } delas difere das desta pasta
   *[other] { $count } delas diferem das desta pasta
 }
views-import-title = { $count ->
    [one] { $count } música tem outras visões aqui
   *[other] { $count } músicas têm outras visões aqui
 }
views-import-append = Somar: manter as visões daqui e acrescentar as importadas
views-import-overwrite = Substituir: trocar as visões daqui pelas importadas
views-import-cancel = Cancelar: não importar nada
views-import-hint = { $new ->
    [one] { $new } música nova e { $same } iguais são importadas de qualquer forma
   *[other] { $new } músicas novas e { $same } iguais são importadas de qualquer forma
 }
views-none-kept = Esta execução não guarda visões: PM_VIEWS está definida e vazia
views-no-hash = O arquivo desta música não é conhecido, então ela não tem visões
views-cannot-save = Não foi possível salvar as visões: { $error }
views-saved-changes = Mudanças salvas em “{ $name }”
views-saved-new = “{ $name }” salva: F2 a renomeia
views-applied = Visão “{ $name }”
views-applied-missing = { $count ->
    [one] Visão “{ $name }”: uma das suas partes não está nesta música
   *[other] Visão “{ $name }”: { $count } das suas partes não estão nesta música
 }
views-delete-confirm = Pressione Delete de novo (ou clique com o botão direito) para apagar “{ $name }”
views-deleted = “{ $name }” apagada
views-folder-now = Pasta das visões: { $folder }
views-exported = { $count ->
    [one] Visões de { $count } música exportadas para { $folder }
   *[other] Visões de { $count } músicas exportadas para { $folder }
 }
views-cannot-export = Não foi possível exportar as visões: { $error }
views-nothing-to-import = Nenhuma visão para importar em { $folder }
views-cannot-read = Não foi possível ler { $folder }: { $error }
views-left-in-old = As visões da pasta antiga ficam onde estão
views-nothing-imported = Nada importado
views-imported-appended = { $new ->
    [one] Visões: { $new } música nova, { $changed } somadas, { $same } iguais
   *[other] Visões: { $new } músicas novas, { $changed } somadas, { $same } iguais
 }
views-imported-overwritten = { $new ->
    [one] Visões: { $new } música nova, { $changed } substituídas, { $same } iguais
   *[other] Visões: { $new } músicas novas, { $changed } substituídas, { $same } iguais
 }
views-not-views = { $count ->
    [one] , { $count } arquivo que não é de visões
   *[other] , { $count } arquivos que não são de visões
 }
views-cannot-bring = Não foi possível trazer as visões: { $error }
