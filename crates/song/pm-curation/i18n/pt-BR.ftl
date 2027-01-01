# As páginas do PM Package Builder, em português do Brasil.
#
# Linguagem simples de aplicativo, como nos catálogos do KaraokeMachine: uma ou duas frases, a
# consequência primeiro, e uma palavra para o controle em vez de uma explicação dele. As chaves são
# as do KaraokeMachine onde as duas ferramentas querem dizer a mesma coisa.
#
# `locale` é a língua desta interface e `language` é a de uma música; nenhuma chave atravessa as duas.
# Os dados ficam como chegam: títulos, artistas, pastas e etiquetas são valores, nunca traduzidos.
#
# Uma mensagem que leva um número ou um nome é composta no Rust (`msg_with`); a marcação leva uma
# chave e mais nada.

## O cabeçalho

app-name = PM Package Builder
nav-songs = Músicas
nav-lyrics = Letras
nav-lyrics-title = procurar uma música por um trecho da letra
nav-favorites = Favoritas
nav-packages = Pacotes
nav-folders = Pastas
nav-duplicates = Repetidas
nav-scan = Leitura
nav-settings = Ajustes
nav-root-title = abrir outra pasta
header-songs = { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 }
header-files = { $count ->
    [0] { $count } arquivos
    [one] { $count } arquivo
   *[other] { $count } arquivos
 }
header-failed = { $count } com falha
header-favorites = { $count ->
    [0] { $count } favoritas
    [one] { $count } favorita
   *[other] { $count } favoritas
 }
header-no-sound = sem som
header-builder = ▶ aqui
header-builder-title = o ▶ toca as músicas aqui, no Package Builder; mude em Configurações
header-app = ▶ PianoMachine
header-app-title = o ▶ envia as músicas para o PianoMachine em
header-version-title = a versão deste programa
header-quit = Sair
header-quit-title = parar o Package Builder
header-open-browser = Abrir no navegador
header-open-browser-title = abrir esta página no seu navegador de sempre

## O que o ui.js diz, entregue no corpo da página

js-answered = { "{" }what{ "}" } respondeu { "{" }status{ "}" }
js-unreachable = Não foi possível falar com o Package Builder. Ele parou?
js-timed-out = { "{" }what{ "}" } demorou demais e foi abandonado.
js-swap-failed = Não foi possível desenhar a resposta de { "{" }what{ "}" }.
js-the-tool = o Package Builder

## Palavras comuns

action-save = Salvar
action-cancel = Cancelar
action-apply = Aplicar…
action-delete = Excluir
action-remove = Tirar
action-yes = Sim, fazer
any = qualquer
back-to-songs = Voltar para as músicas
not-shown = Não mostrada

## Abrir uma pasta

open-title = Abrir uma pasta
open-back = ← voltar
open-choose-a-folder = Escolha uma pasta de arquivos MIDI e KAR para organizar
open-recent = Recentes
open-not-found = não encontrada — um disco desconectado?
open-database-gone = o .pmbuild dela sumiu
open-forget-title = Tirar desta lista; nada é excluído
open-browse = Procurar
open-browse-this-computer = Procurar neste computador…
open-or-type-a-path = Ou digite um caminho
open-open = Abrir
open-create-here = Começar a organizar aqui
open-create-here-title = Começar a organizar esta pasta: cria pm-package-builder.pmbuild dentro dela
open-top-title = Todos os discos
open-this-folder = Abrir esta pasta
open-create-database = Começar a organizar esta pasta
open-this-computer = Este computador
open-curated = organizada
open-curated-title = Organizada: tem um .pmbuild
open-no-folders = Nenhuma pasta aqui.
open-home = Pasta pessoal
open-music = Músicas
open-type-a-path = Digite o caminho de uma pasta.
open-press-create = Aperte “Começar a organizar aqui” para criar o banco de dados dela.
open-forgotten = Tirada da lista.
open-scanning = Uma leitura está em andamento: pare-a antes de abrir outra pasta.
open-cannot-read = Não foi possível ler { $path }: { $reason }
said-quit = Parado: esta página não responde mais. Você pode fechá-la.
said-browser = Aberto no seu navegador.
said-browser-ours = Daqui só abrem as páginas deste programa.
said-browser-none = Nenhum navegador abriu: { $reason }

## A página Músicas: a barra de filtros

songs-find-placeholder = título ou artista
songs-find-title = começo de palavras no título ou no artista
songs-only-this-artist = Só este artista
songs-artist-title = exatamente este artista; acentos e maiúsculas são ignorados
songs-sort = Ordenar por
songs-sort-title = Título
songs-sort-artist = Artista
songs-sort-suitability = Adequação
songs-sort-lyrics-suitability = Adequação da letra
songs-your-score = A sua nota
songs-sort-parts = Partes
songs-sort-length = Duração
songs-copies = Cópias
songs-language = Língua
songs-sort-updated = Mexidas há pouco
songs-sort-added = Adicionadas há pouco
songs-sort-chords = Acordes mostrados
songs-show-filenames = Nomes dos arquivos
songs-show-filenames-title = mostrar o nome do arquivo de cada música
songs-show-first-words = Início da letra
songs-show-first-words-title = mostrar a primeira linha da letra de cada música
songs-show-warnings = Avisos
songs-show-warnings-title = mostrar o que a análise encontrou de errado em cada música
songs-all-initials = Todas
songs-band-quality = Qualidade
songs-suitability-title = o quanto os instrumentos da música se separam em partes, de 0 a 10
songs-suitability-good = 8–10, boa
songs-suitability-fair = 5–7, razoável
songs-suitability-poor = 0–4, fraca
songs-suitability-unset = sem nota
songs-lyrics-suitability-title = o quanto a letra da música serve para cantar junto, de 0 a 10; não conta na adequação
songs-your-score-title = a sua nota para o quanto a música se separa bem, de 0 a 10
songs-unrated = sem a sua nota
songs-rated = com a sua nota
songs-parts-title = quantas partes ela tem
songs-parts-many = 5 ou mais
songs-band-song = Música
songs-language-unknown = — desconhecida
songs-language-any-set = — qualquer uma, se houver
songs-tags = Etiquetas
songs-add-tag-title = só as músicas com esta etiqueta; escolha outra para limitar mais
songs-add-one = — acrescentar uma
songs-lyrics = Letra
songs-with-words = com letra
songs-without-words = sem letra
songs-backing-track = nenhuma parte a toca
songs-backing-track-title = Músicas com letra que nenhuma parte toca sozinha: playbacks, com a melodia deixada para quem canta
songs-chords = Acordes
songs-chords-title = Quanto de uma música os rolos de piano nomeariam acordes (detectados, na parte que os nomeia por mais tempo), e se o arquivo traz uma cifra
songs-chords-shown = mostrados em 90% da música ou mais
songs-chords-chart = o arquivo tem cifra
songs-chords-agrees = a detecção concorda com a cifra (70%+)
songs-chords-few = mostrados em menos da metade
songs-chords-good = folha de acordes: quase todos certos
songs-chords-poor = folha de acordes: muitos errados
songs-band-state = Situação
songs-favorite = Lista
songs-working-lists = Listas de trabalho
songs-filed = Guardada
songs-filed-title = se a música está em alguma lista, e se essa lista é definitiva ou de trabalho
songs-in-any-favorite = em alguma lista
songs-in-filed-favorite = em lista definitiva
songs-in-no-favorite = em nenhuma lista
songs-in-no-filed-favorite = em nenhuma lista definitiva
songs-copies-title = quantos arquivos idênticos no disco são esta música
songs-more-than-one = mais de 1
songs-more-than-ten = mais de 10
songs-added = Adicionada
songs-added-title = quando uma leitura encontrou a música pela primeira vez
songs-added-day = hoje
songs-added-week = nesta semana
songs-added-month = neste mês
songs-added-over-month = há mais de um mês
songs-every-version = Todas as versões
songs-every-version-title = mostrar todas as versões de um grupo de músicas quase idênticas, e não só a melhor
songs-not-packaged = Fora de pacotes
songs-only-deleted = Só as jogadas fora
songs-only-deleted-title = só as músicas jogadas fora

## A página Músicas: o que a limita

chips-showing = mostrando
chips-remove-title = parar de filtrar por isto
chips-clear-all = limpar tudo
chip-words = letra: { $value }
chip-artist = artista: { $value }
chip-initial = começa com { $value }
chip-folder = pasta: { $value }
chip-favorite = em { $value }
chip-suitability = adequação: { $value }
chip-lyrics-suitability = adequação da letra: { $value }
chip-user-score = a sua nota: { $value }
chip-filed = guardada: { $value }
chip-copies = cópias: { $value }
chip-added = adicionada: { $value }
chip-language = língua: { $value }
chip-parts = partes: { $value }
chip-lyrics = letra: { $value }
chip-chords = acordes: { $value }
chip-tag = etiqueta: { $value }
chip-every-version = todas as versões
chip-unpackaged = fora de pacotes
chip-deleted = jogadas fora

## A página Músicas: as abas de curadoria

curate-favorites = Favoritas
curate-package = Pacote
curate-tags = Etiquetas
curate-language = Língua
curate-delete = Excluir
songs-put-into = Pôr em
songs-take-out-of = Tirar de
songs-scope-ticked = as músicas marcadas
songs-scope-matching = todas as músicas do filtro
songs-no-favorites = Crie primeiro uma lista na página Favoritas.
songs-make-package-called = Fazer um pacote chamado
songs-package-placeholder = Cancioneiro de piano
songs-from-filter = com todas as músicas do filtro
songs-make = Fazer…
songs-add = Pôr
songs-to = em
curate-add = Adicionar
songs-no-packages = Crie primeiro um pacote na página Pacotes.
songs-tag = Etiquetar
songs-untag = Tirar a etiqueta
songs-with = com
songs-tag-placeholder = lenta, clássica…
songs-set-language-of = Definir a língua de
songs-set = Definir…
songs-language-note = A língua ajuda o player a ler a letra de uma música na codificação certa.
songs-delete = Jogar fora
songs-undelete = Trazer de volta
songs-delete-note = Uma música jogada fora sai da lista e de todas as contagens; os arquivos dela ficam no disco, e “Só as jogadas fora” a traz de volta.

## A página Músicas: as linhas

songs-no-matches = Nada corresponde.
songs-never-scanned = Se esta pasta nunca foi lida, mande lê-la.
songs-select-all-title = marcar todas as músicas desta página
column-artist = Artista
column-title = Título
column-first-words = Início da letra
column-language = Língua
column-length = Dur.
column-suitability = Adequação
column-suitability-title = o quanto os instrumentos dela se separam em partes, de 0 a 10
column-lyrics-suitability = Letra
column-lyrics-suitability-title = o quanto a letra dela serve para cantar junto, de 0 a 10; não conta na adequação
column-score = Nota
column-score-title = A sua nota, de 0 a 10: parte da adequação
column-parts = Partes
column-parts-title = quantas partes foram sugeridas
column-copies = Cópias
column-copies-title = quantos arquivos idênticos no disco
column-versions = Versões
column-versions-title = quantas versões quase idênticas
songs-range = { $first }–{ $last } de { $total }
songs-range-none = nada
pager-scanning = lendo
pager-scanning-title = uma leitura está em andamento: a lista cresce conforme ela lê
pager-first-title = a primeira página
pager-previous = ← Anteriores
pager-next = Próximas →
pager-last-title = a última página
row-play-title = tocar, com as partes dela, onde o cabeçalho diz
row-playing-title = Tocando — aperte para parar
row-sent-title = A última música enviada ao PianoMachine — aperte para tocar de novo
row-favorite-none = Pôr numa lista
row-favorite-some = { $count ->
    [0] Em { $count } listas
    [one] Em 1 lista
   *[other] Em { $count } listas
 }
row-edit-title = editar o título e o artista
row-parts-title = editar as partes, as correções e a transposição
row-words-title = outras músicas com esta letra
row-only-artist-title = só este artista
row-deleted = jogada fora
row-deleted-title = Jogada fora: não está em lista nem contagem nenhuma
row-from-file-name = nome do arquivo
row-no-title-title = ninguém deu um nome e o arquivo não trazia título: este é o nome do arquivo
row-edited = editada
row-edited-title = alguém mudou o título ou o artista
row-file-name-title = nome do arquivo
row-score-title = a sua nota para o quanto ela se separa bem em partes, de 0 a 10
row-versions-title = versões quase idênticas desta música
row-hidden-version = de lado
row-hidden-version-title = uma versão deixada de lado: a lista mostra outra no lugar dela
row-which-favorite = Em qual lista?
row-no-favorites = Nenhuma lista ainda.
row-new-favorite = Uma nova lista
row-create-and-file = Criar e guardar
said-playing = Tocando { $title }
said-cannot-play = Não foi possível tocar: { $reason }
said-playing-on-app = Tocando { $title } no PianoMachine em { $url }

## Ações em lote

confirm-language = Definir a língua de { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 }?
confirm-language-clear = Limpar a língua de { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 }?
confirm-tag = Etiquetar { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 } com { $tag }?
confirm-untag = Tirar a etiqueta { $tag } de { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 }?
confirm-delete = Jogar fora { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 }?
confirm-undelete = Trazer de volta { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 }?
confirm-file = Pôr { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 } em { $favorite }?
confirm-unfile = Tirar { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 } de { $favorite }?
confirm-add-to-package = Pôr { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 } no pacote?
confirm-package-from-filter = Fazer { $name } com { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 }?
said-tick-some = Marque algumas músicas primeiro.
said-choose-favorite = Escolha uma lista.
said-favorite-gone = Essa lista não existe mais.
said-language-set = Língua definida para { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 }.
said-tagged = { $count ->
    [0] { $count } músicas etiquetadas
    [one] { $count } música etiquetada
   *[other] { $count } músicas etiquetadas
 }.
said-untagged = { $count ->
    [0] { $count } músicas sem a etiqueta
    [one] { $count } música sem a etiqueta
   *[other] { $count } músicas sem a etiqueta
 }.
said-deleted = { $count ->
    [0] { $count } músicas jogadas fora
    [one] { $count } música jogada fora
   *[other] { $count } músicas jogadas fora
 }.
said-undeleted = { $count ->
    [0] { $count } músicas trazidas de volta
    [one] { $count } música trazida de volta
   *[other] { $count } músicas trazidas de volta
 }.
said-filed-into = { $count ->
    [0] { $count } músicas postas
    [one] { $count } música posta
   *[other] { $count } músicas postas
 } em { $favorite }.
said-took-out = { $count ->
    [0] { $count } músicas tiradas
    [one] { $count } música tirada
   *[other] { $count } músicas tiradas
 } de { $favorite }.
said-filed = { $count ->
    [0] { $count } músicas guardadas
    [one] { $count } música guardada
   *[other] { $count } músicas guardadas
 }.

## A página de uma música

song-back = ← Músicas
song-tab-details = Detalhes
song-tab-parts = Partes
song-tab-files = Arquivos
song-tab-filing = Organização
song-tab-lyrics = Letra
song-the-song = A música
song-title = Título
song-artist = Artista
song-notes = Anotações
song-empty-goes-back = Um título ou artista vazio volta ao que o arquivo dizia.
song-length = Duração
song-note-count = Notas
song-notes-on-channels = { $notes } em { $channels ->
    [0] { $channels } canais
    [one] { $channels } canal
   *[other] { $channels } canais
 }
song-words = Letra
song-lines = { $count ->
    [0] { $count } linhas
    [one] { $count } linha
   *[other] { $count } linhas
 }
song-none = nenhuma
song-unknown = desconhecido
song-found = Encontrada
song-edited = Editada
song-never = nunca
song-id = Id
song-suitability = Adequação
component-arrangement = Arranjo
component-channels = Um instrumento por parte
component-selectors = Seletores necessários
component-range = Extensão tocável
component-curator = Nota de quem organiza
component-of-two = { $value } / 2
component-rated = { $value } / 2 (nota { $rating })
component-not-rated = sem nota
song-lyrics-suitability = Adequação da letra
song-lyrics-suitability-note = O quanto a letra serve para cantar junto, avaliada como o KaraokeMachine avalia. O PianoMachine não precisa de letra, então isto não conta na adequação.
component-lyrics = Letra
component-sync = Sincronia com a música
component-of-three = { $value } / 3
song-rate = Dar nota
song-melody = Linha cantada:
song-melody-note = O canal que toca a melodia da letra, encontrado como o KaraokeMachine encontra. Só é mostrado: não muda nenhuma nota nem o que um pacote toca.
song-melody-channel = canal { $channel }, { $confidence }% de certeza, por { $signals }.
song-melody-none = nenhum indicado: { $why }.
song-melody-not-looked = ainda não procurado; escaneie de novo.
song-chords = Acordes:
song-chords-note = Detectados como os rolos de piano do player os nomeiam, na parte sugerida que os nomeia por mais tempo; a concordância é com as marcas de acorde do próprio arquivo, na fundamental e em maior ou menor. Só é mostrado: não muda nenhuma nota nem o que um pacote toca.
song-chords-named = nomeados em { $coverage }% da música
# How far the chords a sheet of the lyrics detects can be believed, a score of 100.
song-chords-good = uma folha de acordes dela sairia quase toda certa (confiança { $confidence }%)
song-chords-fair = uma folha de acordes dela precisa ser conferida de ouvido (confiança { $confidence }%)
song-chords-poor = uma folha de acordes dela sairia com muitos erros (confiança { $confidence }%)
song-chords-chart = o arquivo marca { $marks } acordes, mas pouco deles pôde ser comparado com o que é detectado
song-chords-chart-agrees = o arquivo marca { $marks } acordes, e a detecção concorda com eles { $agreement }% do tempo
song-chords-not-looked = ainda não procurados; escaneie de novo.
melody-signal-track-name = o nome da trilha
melody-signal-lyric-alignment = notas nas sílabas
melody-signal-note-per-syllable = uma nota para cada sílaba
melody-signal-monophonic = uma nota por vez
melody-signal-vocal-range = uma extensão cantável
melody-signal-conventional-channel = canal 4, o costume do karaokê
melody-abstained-no-candidates = só a bateria toca
melody-abstained-nothing-monophonic = nenhum canal toca uma nota por vez
melody-abstained-outside-vocal-range = toda linha simples está fora da extensão do canto
melody-abstained-silent-under-the-words = as linhas simples param enquanto a letra é cantada
melody-abstained-no-supporting-evidence = nada liga algum canal ao canto
melody-abstained-ambiguous = dois canais são igualmente prováveis
song-sings = canta
song-sings-title = Toca o canal da linha cantada
song-drums = Bateria
## O editor de partes da página da música.
parts-title = Partes
parts-edit = Editar as partes
parts-page-back = ← A música
parts-send = Tocar no app
parts-send-title = Mandar para o app PianoMachine, para tocar com as partes, as correções e a transposição mostradas aqui
parts-no-transpose = nenhuma
parts-edited = editadas
parts-edited-title = Alguém mudou estas partes ou correções: é o que um pacote toca.
parts-suggested = sugeridas
parts-suggested-title = Ninguém mudou estas ainda: são as que o Builder sugeriu.
parts-back = Voltar à sugestão
parts-back-confirm = Pôr de volta as partes sugeridas e as correções automáticas? As suas mudanças nelas se perdem.
parts-note = O que um pacote toca desta música, e o que quem toca pode escolher. Cada mudança é salva na hora.
parts-no-problems = Sem problemas: um pacote pode levar estas partes.
parts-problems = Um pacote ainda não pode levar estas partes:
parts-test-play = Tocar ou pausar aqui
parts-test-position = Onde está tocando
parts-test-note = Solo ouve só as partes em solo; Mudo silencia uma. Mudam só o que você ouve aqui, nunca a música.
parts-test-on-app = As músicas tocam no app PianoMachine (Configurações), então solo e mudo são dele: experimente as partes lá.
parts-hear = Ouvir
parts-solo = Solo
parts-solo-title = Ouvir só as partes em solo
parts-mute = Mudo
parts-mute-title = Silenciar esta parte
parts-name-and-instrument = Nome e instrumento
parts-name = Nome
parts-instrument = Instrumento
parts-percussion = Bateria (sem instrumento)
parts-notes = Notas
parts-keys = Teclas
parts-channels = Canais
parts-tracks = Trilhas
parts-up = Subir
parts-down = Descer
parts-change = Mudar…
parts-split = Dividir
parts-split-key = Dividir na tecla
parts-split-key-note = As notas abaixo dela vão para uma parte, o resto para outra. Uma tecla é um nome (C4) ou um número (60).
parts-split-time = Dividir no segundo
parts-split-time-note = As notas que começam antes vão para uma parte, o resto para outra. Começa onde a música está tocando.
parts-split-track = Dividir por trilha
parts-split-track-note = Uma parte para cada trilha de onde vêm as notas dela.
parts-merge-into = Juntar em
parts-merge = Juntar
parts-selectors = Quais notas ela leva
parts-selectors-note = Uma parte leva toda nota que qualquer um destes pegue. Um campo vazio pega tudo.
parts-channel-label = Canal
parts-channel = Canal { $channel }
parts-track = Trilha
parts-any = qualquer
parts-low = Tecla mais grave
parts-high = Tecla mais aguda
parts-from = Do segundo
parts-start = início
parts-to = Até o segundo
parts-end = fim
parts-add-selector = Levar também o canal
parts-add = Adicionar
parts-delete = Apagar esta parte
parts-delete-note = As notas dela ficam sem parte.
parts-unassigned = Notas sem parte
parts-unassigned-note = Elas soam no PianoMachine, mas ninguém pode escolhê-las.
parts-add-part = Adicionar uma parte para o
parts-add-choice = canal { $channel }, { $instrument }
parts-add-choice-loose = , com notas sem parte
parts-resuggest = Sugerir de novo
parts-resuggest-title = Trocar todas as partes pelas que o Builder sugere para esta música
parts-resuggest-confirm = Trocar todas as partes pelas sugeridas?
parts-in-no-part = nenhuma parte
parts-file-channels = Canais do arquivo
parts-file-channels-note = o que cada canal e trilha toca, e qual parte leva
parts-at-once = Juntas
parts-at-once-title = O máximo de notas soando juntas
parts-instruments = Instrumentos
parts-goes-to = Vai para
parts-fixes = Correções
parts-fixes-note = Correções aplicadas quando a música toca, antes que as notas vão para as partes.
parts-no-fixes = Nenhuma.
parts-fix-automatic = do arquivo
parts-fix-automatic-title = O próprio arquivo pede esta correção
parts-fix-suggested = Sugerida:
parts-fix-suggested-add = adicione em Editar as partes
parts-fix-kind = O que a correção faz
parts-fix-kind-mute = Silenciar um canal
parts-fix-kind-program = Tocar um canal como um instrumento
parts-fix-kind-bank = Ignorar a seleção de banco de um canal
parts-fix-kind-bend = Recentralizar o pitch bend de um canal
parts-fix-program = O instrumento, para "Tocar um canal como um instrumento"
parts-add-fix = Adicionar a correção
parts-transpose = Transpor
parts-semitones = semitons
parts-transpose-note = Quanto a música é movida quando abre, para cima ou para baixo; quem toca ainda pode mudar. As teclas que uma parte pede são conferidas como vão tocar.
parts-copy = Partes de outra versão
parts-copy-note = Um arquivo quase idêntico da mesma música: as partes e correções dele podem ir para este.
parts-copy-from = Usar as partes dela
parts-copy-confirm = Trocar as partes e correções desta música pelas daquela versão?
parts-count = { $count ->
    [0] { $count } partes
    [one] { $count } parte
   *[other] { $count } partes
}
fix-mute-channel = O canal { $channel } fica em silêncio
fix-force-program = O canal { $channel } toca como { $program }
fix-ignore-bank = O canal { $channel } ignora a seleção de banco
fix-recenter-bend = O canal { $channel } tem um bend deixado fora do centro recentralizado
fix-unknown = Uma correção que esta versão não conhece, guardada e não aplicada
part-refused-form = Essa mudança não faz sentido: recarregue a página e tente de novo.
part-refused-no-part = Não há parte { $part }.
part-refused-channel = Os canais vão de 1 a 16.
part-refused-key = Divida numa tecla de C#-1 a G9.
part-refused-key-name = Uma tecla é um nome como C4 ou F#2, ou um número de 0 a 127.
part-refused-seconds = Um tempo é um número de segundos, como 12.5.
part-refused-track = Uma trilha é um número inteiro, ou vazio para todas.
part-refused-transpose = Transponha por um número inteiro de semitons, de -24 a 24.
part-refused-one-track = A parte “{ $name }” toca numa trilha só: não há o que dividir.
part-refused-merge-itself = Uma parte não pode ser juntada nela mesma.
part-refused-no-name = Uma parte precisa de um nome.
part-refused-keys = A tecla mais grave não pode estar acima da mais aguda.
part-refused-times = Um intervalo de tempo tem que acabar depois de começar.
part-refused-no-selector = Essa parte não tem esse seletor: recarregue a página.
part-refused-last-selector = Uma parte fica com pelo menos um seletor: apague a parte em vez disso.
part-refused-one-side = A parte “{ $name }” não tem nada de um dos lados desse ponto.
part-name-below = { $name } abaixo de { $value }
part-name-from-key = { $name } a partir de { $value }
part-name-until = { $name } até { $value }
part-name-from-time = { $name } a partir de { $value }
part-name-track = { $name }, trilha { $value }
part-name-drums = Bateria
part-name-channel = Canal { $channel }
problem-no-parts = Ela não tem partes.
problem-no-channel = A parte “{ $name }” leva o canal { $channel }, onde o arquivo não toca nota.
problem-no-track = A parte “{ $name }” leva a trilha { $track }, onde o arquivo não toca nota.
problem-overlap = As partes “{ $first }” e “{ $second }” levam as duas { $key } no canal { $channel } em { $at }.
problem-overlap-more = { $count ->
    [0] …e mais { $count } notas que duas partes levam.
    [one] …e mais uma nota que duas partes levam.
   *[other] …e mais { $count } notas que duas partes levam.
}
problem-empty-part = A parte “{ $name }” não leva nota nenhuma.
refused-copy-parts = Não copiado, pois não serve para este arquivo: { $reason }{ $more ->
    [0] {""}
   *[other] {" "}(e mais { $more })
}
songs-curated = Editadas
songs-curated-title = Se alguém editou as partes ou as correções
songs-curated-edited = editadas
songs-curated-suggested = ainda sugeridas
row-parts-edited-title = Alguém editou as partes ou as correções
chip-curated = partes: { $value }
song-favorites = Favoritas
song-packages = Pacotes
song-in-no-package = Em nenhum pacote.
song-number = número { $number }
song-files = Arquivos
song-other-versions = Outras versões
said-saved = Salvo.
said-rated = Nota dada.
said-filed-one = Guardada.
said-taken-out = Tirada.

## Favoritas

favorites-new-placeholder = Uma nova lista
favorites-create = Criar
favorites-name = Nome
favorites-songs = Músicas
favorites-working-list = Lista de trabalho
favorites-working-list-title = Músicas à espera de decisão, e não guardadas
favorites-set-aside-title = Uma lista de trabalho: onde as músicas esperam em vez de serem guardadas
favorites-rename = Renomear
favorites-none-yet = Nenhuma lista ainda.
favorites-note = Uma lista favorita é onde se põe a decisão sobre uma música; um pacote pode vir das listas. Marque uma como lista de trabalho para músicas à espera de decisão, e não guardadas: o filtro Guardada da página Músicas distingue as duas.
favorites-delete-confirm = Excluir a lista { $name }? As músicas dela continuam na pasta.
favorites-imported = KaraokeMachine
favorites-imported-from = Importada de { $name }: altere no KaraokeMachine e importe de novo.
favorites-imported-title = Importada do KaraokeMachine: altere lá e importe de novo.
said-made = Criada.
said-renamed = Renomeada.
said-deleted-one = Excluída.
said-now-a-working-list = Agora é uma lista de trabalho.
said-now-a-filing = Agora é uma lista definitiva.

## Pacotes

packages-new = Novo pacote
packages-name = Nome
packages-name-placeholder = Cancioneiro de piano
packages-version = Versão
packages-publisher = Quem publica
packages-first-number = Primeiro número
packages-numbering = As músicas são numeradas a partir do primeiro número, na ordem em que entram.
packages-create = Criar
packages-filling = Encher um
packages-filling-note = Acrescente músicas pela página Músicas (a aba Pacote põe as músicas marcadas ou todas as de um filtro), ou faça um pacote vir das listas, na página dele, e aperte “Pôr o que é novo”. Cada música entra com as partes que o Builder sugere para ela, com a sua nota.
packages-none-yet = Nenhum pacote ainda.
packages-from = A partir de
packages-last-built = Montado em
packages-never = nunca
packages-delete-confirm = Excluir o pacote { $name }? As músicas ficam; um arquivo já montado também.
package-back = ← Pacotes
package-find-songs = Procurar músicas fora de pacotes →
package-id = Id
package-id-title = Um pacote mantém o id entre as versões
package-tab-songs = Músicas
package-tab-sources = Fontes
package-tab-build = Montagem
package-advanced = Avançado
package-renumber = Renumerar a partir de { $number }
package-renumber-confirm = Numerar todas as músicas de novo, uma depois da outra a partir de { $number }, na ordem delas?
package-renumber-note = Fecha os buracos que as músicas tiradas deixaram.
package-no-sources = Nenhuma lista ainda: um pacote que vem de listas recebe o que está guardado nelas.
package-working-list = lista de trabalho
package-no-favorites = Crie primeiro uma lista na página Favoritas.
package-every-list-is-a-source = Todas as listas já são fonte deste pacote.
package-also-source-from = Vir também de
package-add-new = Pôr o que é novo
package-add-new-note = Põe as músicas guardadas nestas listas que ainda não estão no pacote, numeradas depois da última. Nada é tirado.
package-file = Arquivo
package-build = Montar
package-build-note = Cada música entra com as partes e as correções sugeridas, com a sua nota. Uma música que não pode entrar interrompe a montagem, com todos os motivos listados.
package-empty = Nenhuma música ainda.
package-count = { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 }
package-number = Nº
package-source-missing = Nenhuma cópia do arquivo está mais no disco.
package-numbering-note = O número é seu: tirar uma música deixa um buraco, que Renumerar fecha.
said-choose-package = Escolha um pacote.
said-added = { $count ->
    [0] { $count } músicas postas
    [one] { $count } música posta
   *[other] { $count } músicas postas
 }.
said-added-some = { $count ->
    [0] { $count } músicas postas
    [one] { $count } música posta
   *[other] { $count } músicas postas
 } (as outras já estavam nele).
said-nothing-new = Nada de novo: toda música guardada ali já está no pacote.
said-no-match = Nenhuma música corresponde ao filtro.
said-number-whole = Um número é um número inteiro a partir de 1.
said-numbered = Numerada.
said-removed = Tirada.
said-renumbered = Renumerado.
said-source-added = Agora vem de { $name }. Aperte Pôr o que é novo para trazer as músicas dela.
said-source-removed = Não vem mais de { $name }. As músicas que ela pôs ficam.
said-say-where = Diga onde gravar o pacote.
said-built = { $name } montado com { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 } em { $path }.

## Pastas e repetidas

folders-all = todas as pastas
folders-none = Nada aqui ainda. Leia a pasta para contar as músicas dela.
folders-folder = Pasta
folders-songs-title = Músicas distintas nela ou abaixo dela
folders-suitability-title = A adequação média delas
folders-up = ← subir
folders-files-here = arquivos nesta pasta
folders-browse = Abrir
folders-only-this = Só estas músicas
duplicates-heading = Músicas quase idênticas
duplicates-none = Não há duas músicas que toquem as mesmas notas. Uma leitura as agrupa conforme lê.
duplicates-found = { $groups ->
    [0] { $groups } grupos
    [one] { $groups } grupo
   *[other] { $groups } grupos
 } de músicas que tocam as mesmas notas; { $hidden ->
    [0] { $hidden } versões estão
    [one] { $hidden } versão está
   *[other] { $hidden } versões estão
 } de lado, atrás da melhor de cada grupo (a de maior adequação, depois a de mais cópias no disco).
duplicates-nothing-to-judge = Nada aqui pede julgamento: a página Músicas lista a melhor versão de cada grupo, e a caixa Todas as versões lista todas, para ouvir as duas.
duplicates-every-version = Todas as versões →
duplicates-look-again = Agrupar de novo
duplicates-look-again-note = Do zero, sobre todas as músicas como estão agora.
duplicates-identical-heading = Arquivos idênticos
duplicates-identical = Arquivos com os mesmos bytes já são uma música só: { $count ->
    [0] { $count } músicas têm
    [one] { $count } música tem
   *[other] { $count } músicas têm
 } mais de uma cópia no disco.
duplicates-more-than-one-copy = Músicas com mais de uma cópia →
said-grouped = Agrupadas de novo: { $groups ->
    [0] { $groups } grupos
    [one] { $groups } grupo
   *[other] { $groups } grupos
 }, { $hidden } de lado.
said-scan-groups = Uma leitura está em andamento: ela agrupa quando terminar.

## Letras

lyrics-contain = A letra tem
lyrics-part-of-a-line = um trecho de uma linha
lyrics-how-it-matches = Todas as palavras precisam estar na música; acentos e maiúsculas são ignorados.
lyrics-put-ticked-in = Pôr as músicas marcadas em
lyrics-file-them = Guardar
lyrics-type-a-line = Digite uma linha, ou um trecho dela.
lyrics-none-indexed = Nenhuma música tem letra ainda. Leia a pasta primeiro.
lyrics-not-found = Nenhuma música canta isso.

## Leitura

scan-reads = Lê todo arquivo MIDI e KAR dentro de { $root }, sugere as partes de cada música e dá uma nota para o quanto elas se separam.
scan-unchanged-skipped = Arquivos que não mudaram desde a última leitura são pulados. “Reler tudo” lê todos os arquivos, para depois de uma mudança no cálculo da nota das músicas.
scan-changed = Ler o que mudou
scan-reanalyze = Reler tudo
scan-last-run = Terminada { $when }
scan-never-run = Nunca lida
scan-none-yet = Nenhuma leitura desde que a pasta foi aberta.
scan-finished = Terminada
scan-tally = { $found ->
    [0] { $found } arquivos de música
    [one] { $found } arquivo de música
   *[other] { $found } arquivos de música
 } encontrados · { $read } de { $total } novos ou alterados lidos
scan-failed = { $count } não puderam ser lidos
scan-stopping = Parando…
scan-stop = Parar
scan-stop-title = Para depois dos arquivos que estão sendo lidos agora; o que foi lido fica salvo
scan-stopped-early = Parou antes de terminar: o que foi lido fica salvo, e a próxima leitura continua.
scan-steps = Etapas
scan-step-looking = Procurando arquivos
scan-step-reading = Lendo arquivos novos e alterados
scan-step-forgetting = Esquecendo arquivos que sumiram
scan-step-grouping = Agrupando músicas quase idênticas
scan-step-folders = Contando as pastas
step-not-needed = não foi preciso
scan-browse-what-was-found = Ver o que foi encontrado →
failures-heading = Arquivos que não foram lidos
failures-count = Quantos
failures-reason = Motivo
failures-example = Exemplo
failures-set-aside = Deixar de lado
failures-set-aside-title = Deixá-los de lado: eles deixam de contar como ilegíveis. Os arquivos ficam no disco.
failures-restore = Trazer de volta
failures-dismissed = { $count ->
    [0] { $count } arquivos de lado
    [one] { $count } arquivo de lado
   *[other] { $count } arquivos de lado
 }
failures-still-here = Eles continuam no disco, e continuam sendo lidos a cada leitura.
failure-unreadable = não foi possível ler o arquivo no disco
failure-not-midi = não é um arquivo MIDI, ou está danificado
failure-no-notes = um arquivo MIDI sem nenhuma nota
failure-other = não foi possível ler

## Ajustes

settings-this-folder = Esta pasta
settings-publisher = Novos pacotes são publicados por
settings-default-tags = Etiquetas oferecidas antes de qualquer música tê-las
settings-default-tags-placeholder = clássica, lenta, iniciante
settings-out-folder = Os pacotes são gravados em
settings-kept = Estes ajustes ficam no banco de dados desta pasta, { $database }, e viajam com ele. Uma pasta relativa é lida a partir da raiz.
settings-test-play = Ouvir
settings-soundfont-note = Defina PM_SOUNDFONT com um banco General MIDI, ou inicie o Builder com --soundfont, para tocar com outro banco.
settings-sound-ok = Ouvir usa o SoundFont definido para isso.
settings-play-heading = Onde as músicas tocam
settings-play-on = O ▶ da linha toca a música
settings-play-builder = aqui, no Package Builder
settings-play-app = no PianoMachine, com as partes sugeridas, correções e transposição
settings-app-port = Porta do PianoMachine
settings-app-note = Abra o PianoMachine neste computador e ligue Controle pelo Package Builder nas Configurações dele. A porta é a mostrada quando o campo está vazio, a menos que --api-port a tenha mudado.
app-error-unreachable = O PianoMachine não responde em { $url }: abra-o e ligue Controle pelo Package Builder nas Configurações dele, ou toque aqui. ({ $why })
app-error-refused = O PianoMachine não tocou: { $reason }
app-error-unexpected = Algo que não é o PianoMachine respondeu ({ $status }): { $body }

# The song library packages are sent to (Settings, and Send on a package's page).
settings-library-heading = Biblioteca de músicas
settings-library-none = Os pacotes ainda não são enviados a nenhuma biblioteca de músicas. Uma biblioteca de músicas guarda pacotes para todos os PianoMachine da casa: digite o código ou a senha dela, depois escolha-a abaixo ou digite o endereço.
settings-library-chosen = Enviar, na página de um pacote, o envia para { $name } em { $url }.
settings-library-forget = Parar de enviar para ela
settings-library-code = O código ou a senha dela
settings-library-found = Encontradas na rede de casa
settings-library-looking = Procurando…
settings-library-address = Ou o endereço dela
settings-library-use = Usar esta biblioteca
settings-library-note = O código são os seis dígitos que a biblioteca mostra ao abrir e na própria página, no computador dela, a menos que você tenha escolhido uma senha lá; uma biblioteca neste computador não pede nenhum dos dois. Os pacotes vão só para uma biblioteca de músicas: Tocar continua neste computador, e nenhum app recebe pacotes.
discovered-none = Nenhuma biblioteca de músicas encontrada ainda. O pm-library está rodando em algum computador desta rede? Dá para digitar o endereço dela.
discovered-select = Usar
discovered-already-set = em uso
package-send = Enviar para { $library }
package-send-none = Para enviar pacotes a uma biblioteca de músicas, escolha-a em
said-library-chosen = Os pacotes serão enviados para { $name } em { $url }.
said-library-forgotten = Os pacotes não são mais enviados a nenhuma biblioteca de músicas.
said-sent-to-library = { $name } foi montado e enviado para { $library } em { $url }: { $report }
library-none-chosen = Escolha antes uma biblioteca de músicas nas Configurações.
library-say-where = Digite o endereço de uma biblioteca de músicas, ou escolha uma encontrada.
library-type-the-code = Digite o código que a biblioteca mostra, ou a senha escolhida na página dela, e escolha-a de novo.
library-code-again = Digite o código ou a senha dela de novo nas Configurações.
library-error-unreachable = Nenhuma biblioteca de músicas responde em { $url }: o pm-library está rodando lá? ({ $why })
library-error-an-app = { $url } é um app PianoMachine, não uma biblioteca de músicas: os pacotes vão só para uma biblioteca de músicas.
library-error-not-a-library = O que responde em { $url } não é uma biblioteca de músicas.
library-error-another = Outra biblioteca de músicas responde agora em { $url }; escolha-a de novo nas Configurações se for a que você quer.
library-error-wrong-code = A biblioteca de músicas em { $url } recusou o código ou a senha.
library-error-too-many = A biblioteca de músicas em { $url } recusou códigos errados demais: espere um minuto e tente de novo.
library-error-refused = A biblioteca de músicas não aceitou: { $reason }
library-error-unexpected = A biblioteca de músicas respondeu algo inesperado ({ $status }): { $body }
settings-locale-heading = Idioma destas páginas
settings-locale-note = Lembrado neste computador; enquanto nenhum for escolhido, vale o idioma do navegador.
settings-kmbuild-heading = Importar do KaraokeMachine
settings-kmbuild-path = O .kmbuild do KaraokeMachine
settings-kmbuild-songs = Das suas músicas
settings-kmbuild-names = Os títulos e artistas digitados lá
settings-kmbuild-language = A língua
settings-kmbuild-notes = As notas
settings-kmbuild-overwrite = Substituir o que já está definido aqui, em vez de só preencher o que está vazio
settings-kmbuild-favorites = Listas favoritas
settings-kmbuild-reading = Lendo as listas…
settings-kmbuild-no-lists = Ele não tem listas.
settings-kmbuild-here = Aqui
settings-kmbuild-here-title = Suas músicas nesta pasta, de todas que tem no KaraokeMachine
settings-kmbuild-imported = importada antes: suas músicas são substituídas
settings-kmbuild-taken = uma lista feita aqui tem esse nome
settings-kmbuild-none-here = nenhuma das suas músicas está aqui
settings-kmbuild-import = Importar
settings-kmbuild-note = As músicas são reconhecidas pelos seus bytes, então uma música é achada qualquer que seja sua pasta ou nome de arquivo. Só vem o que uma pessoa digitou, e o .kmbuild é apenas lido. As listas importadas seguem as do KaraokeMachine: não podem ser alteradas aqui, e importar de novo substitui as músicas de cada lista marcada, e o nome dela se foi renomeada lá. Uma lista não marcada fica como está.
said-kmbuild-none = Informe o caminho de um .kmbuild do KaraokeMachine.
said-kmbuild-nothing = Escolha o que importar: um campo das músicas, ou uma lista.
confirm-kmbuild-overwrite = Substituir os títulos, artistas, línguas e notas definidos aqui pelos do KaraokeMachine, onde ele tiver um?
said-kmbuild-songs = { $renamed ->
    [0] Nenhuma música renomeada
    [one] Uma música renomeada
   *[other] { $renamed } músicas renomeadas
}, { $languages ->
    [0] nenhuma língua definida
    [one] uma língua definida
   *[other] { $languages } línguas definidas
}, { $notes ->
    [0] nenhuma nota
    [one] notas de uma música
   *[other] notas de { $notes } músicas
}{ $missing ->
    [0] .
   *[other] ; { $missing } músicas de lá não estão nesta pasta.
}
said-kmbuild-languages-refused = { $count ->
    [0] { $count } línguas não eram um código de língua, e ficaram de fora.
    [one] Uma língua não era um código de língua, e ficou de fora.
   *[other] { $count } línguas não eram um código de língua, e ficaram de fora.
}
said-kmbuild-favorites = { $made } listas importadas, { $updated } atualizadas, { $filed } músicas guardadas{ $missing ->
    [0] .
   *[other] ; { $missing } das suas músicas não estão nesta pasta.
}
said-kmbuild-taken = Não importadas, porque uma lista feita aqui tem o nome: { $names }.
said-kmbuild-gone = Não estão mais no KaraokeMachine, mantidas aqui até serem excluídas: { $names }.
said-kmbuild-empty = { $count ->
    [0] { $count } listas ficaram de fora: nenhuma das suas músicas está nesta pasta.
    [one] Uma lista ficou de fora: nenhuma das suas músicas está nesta pasta.
   *[other] { $count } listas ficaram de fora: nenhuma das suas músicas está nesta pasta.
}

## O que o banco de dados recusa, em palavras

refused-no-folder = Nenhuma pasta está aberta: abra uma primeiro.
refused-busy = A pasta está ocupada (uma leitura está gravando): tente de novo daqui a pouco.
refused-favorite-name = Uma lista precisa de um nome.
refused-favorite-taken = Já existe uma lista chamada { $name }.
refused-favorite-imported = { $name } foi importada do KaraokeMachine e não pode ser alterada aqui: altere lá e importe de novo.
refused-favorite-km-prefix = Uma lista feita aqui não pode começar com { $prefix }: é assim que as importadas se distinguem.
refused-not-kmbuild = { $path } não é um .kmbuild do KaraokeMachine.
refused-no-song = Não existe a música { $id }.
refused-tag-name = Uma etiqueta precisa de um nome.
refused-package-name = Um pacote precisa de um nome.
refused-no-package = Não existe o pacote { $id }.
refused-number-from-one = Os números começam em 1.
refused-number-taken = O número { $number } já está em uso.
refused-not-indexed = { $path } ainda não foi organizada: não tem um .pmbuild.
refused-not-a-folder = { $path } não é uma pasta.
refused-newer = Este .pmbuild foi gravado por um Package Builder mais novo (esquema { $schema }); atualize este.
build-refused = O pacote não foi montado:
build-no-songs = o pacote não tem músicas
build-no-parts = ele não tem partes
build-no-file = nenhuma cópia do arquivo dela está mais no disco
build-other = { $reason }
