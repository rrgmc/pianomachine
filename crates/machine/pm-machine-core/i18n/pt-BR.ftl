# O que o app PianoMachine diz, em português do Brasil. Veja `src/words.rs` e `en.ftl`.

## A folha de teclas

keys-title = Teclas
keys-section-playing = Tocando
keys-section-parts = Partes
keys-section-lanes = Pistas
keys-section-practice = Estudo
keys-section-view = Visual
keys-section-midi = MIDI
keys-key-space = Espaço
keys-key-left-right = Esquerda / Direita
keys-key-h-or-question = H ou ?
keys-key-up-down = Cima / Baixo
keys-play-pause = tocar / pausar
keys-seek = voltar / avançar 5 s
keys-home = ao início, ou ao A
keys-back = voltar às músicas
keys-close-panel = encerrar a organização, ou fechar o painel à direita
keys-sheet = esta folha
keys-color-guide = o guia de cores
keys-language = idioma
keys-settings = configurações
keys-packages-folder = a pasta de pacotes
keys-admin-page = a página no navegador
keys-play-part = uma parte na pista ou fora dela
keys-mute-part = silenciar uma parte
keys-solo-part = solo numa parte
keys-pick-part = escolher uma parte
keys-play-picked = a parte escolhida na pista ou fora dela
keys-mute-solo-picked = silenciar / solo na parte escolhida
keys-unmute-all = tirar o silêncio de toda parte
keys-unsolo-all = tirar o solo de toda parte
keys-reset-parts = zerar as partes
keys-grouping = curadas / por canal
keys-chord-part = a parte escolhida como parte dos acordes, ou de volta à automática
keys-views = as visões da música
keys-next-lane = parte para a próxima pista
keys-new-lane = parte para uma pista nova
keys-picked-next-lane = parte escolhida, próxima pista
keys-picked-new-lane = parte escolhida, pista nova
keys-name-lane = dar nome à pista da parte escolhida
keys-clear-lanes = toda parte fora da pista
keys-speed = mais lento / mais rápido
keys-transpose = transpor
keys-loop = início / fim da repetição, no tempo
keys-loop-exact = início / fim da repetição, exatamente aqui
keys-clear-loop = tirar a repetição
keys-metronome = metrônomo
keys-count-in = contagem
keys-click-volume = clique mais baixo / mais alto
keys-every = Todas as partes liga / desliga
keys-panels = os painéis Pistas, Partes, Prática, Exibição e Configurações
keys-lanes-panel = abrir ou fechar o painel de pistas
keys-clear-stage = ocultar ou restaurar painéis e Todas as partes
keys-lyrics = letra
keys-note-names = nomes das notas
keys-repeated-names = nomes das notas repetidas
keys-every-grid = todas as partes em grade
keys-grid-drums = bateria na grade como quadro / pads
keys-auto-fit = teclas se ajustam ao trecho
keys-colors = cores por nota / parte / oitava
keys-soft-colors = cores de nota mais suaves
keys-part-timelines = linha do tempo das partes sob os nomes
keys-parts-band = a faixa de partes sobre o Palco
keys-drums-always = pads de bateria sempre
keys-instrument-names = nomes dos instrumentos traduzidos / originais
keys-next-port = próxima saída / entrada MIDI
keys-list-ports = listar as saídas / entradas
keys-thru = thru
keys-thin = enxugar para uma ligação lenta
keys-wait = esperar por mim: a música espera suas notas
keys-midi-level = música mais baixa / mais alta no dispositivo

## A lista de músicas

songs-keys = Digite para buscar  Setas escolher  Enter tocar  Ctrl+O abrir um arquivo  Ctrl+Shift+O uma pasta  Ctrl+I instalar pacotes  Ctrl+D estrela  Ctrl+Esq/Dir filtro  Ctrl+Cima/Baixo idioma das músicas  Esc sair  Ctrl+L idioma
songs-count = { $shown } de { $total ->
    [0] { $total } músicas
    [one] { $total } música
   *[other] { $total } músicas
 }
songs-unplayable = ({ $count ->
    [0] { $count } não tocam
    [one] { $count } não toca
   *[other] { $count } não tocam
 })
songs-back = Tab volta à música
songs-none-computer = Nenhuma música ainda: clique em Instalar, ou solte aqui um pacote .pmpkg ou um arquivo MIDI ou KAR
songs-none = Nenhuma música ainda: solte aqui um arquivo MIDI ou KAR
songs-subtitle = { $songs ->
    [0] { $songs } músicas
    [one] { $songs } música
   *[other] { $songs } músicas
 } em { $packages ->
    [0] { $packages } pacotes
    [one] { $packages } pacote
   *[other] { $packages } pacotes
 }
# O mesmo, com os arquivos soltos de uma pasta entre elas.
songs-subtitle-folder = { $songs ->
    [0] { $songs } músicas
    [one] { $songs } música
   *[other] { $songs } músicas
 } em uma pasta
songs-subtitle-both = { $songs ->
    [0] { $songs } músicas
    [one] { $songs } música
   *[other] { $songs } músicas
 } em { $packages ->
    [0] { $packages } pacotes
    [one] { $packages } pacote
   *[other] { $packages } pacotes
 } e uma pasta
songs-none-files = Nenhuma música ainda: copie pacotes .pmpkg para a pasta PianoMachine no app Arquivos
songs-none-install = Nenhuma música ainda: toque em Instalar, ou abra um pacote .pmpkg de Downloads
songs-none-tv = Nenhuma música ainda: envie-as de um celular ou de um computador, no endereço que Pelo celular mostra
songs-no-match = Nenhuma música encontrada.
songs-no-recent = As músicas que você abrir aparecem aqui.
songs-no-favorites = Marque uma música com a estrela para achá-la aqui.

## A lista que o botão Pacotes da lista de músicas abre, quando os pacotes são um botão só

song-packages-title = Mostrar as músicas de

## O botão de idioma da lista de músicas e sua lista

song-language-chip = Idioma: { $language }
song-language-chip-any = Idioma: todos
song-language-title = Mostrar as músicas em
song-language-any = Todos os idiomas
song-language-count = { $language } ({ $count })
song-language-en = Inglês
song-language-pt = Português
song-language-es = Espanhol
song-language-fr = Francês
song-language-de = Alemão
song-language-it = Italiano
song-language-nl = Holandês
song-language-sv = Sueco
song-language-no = Norueguês
song-language-da = Dinamarquês
song-language-fi = Finlandês
song-language-pl = Polonês
song-language-cs = Tcheco
song-language-hu = Húngaro
song-language-ro = Romeno
song-language-ru = Russo
song-language-uk = Ucraniano
song-language-el = Grego
song-language-tr = Turco
song-language-he = Hebraico
song-language-ar = Árabe
song-language-hi = Híndi
song-language-ja = Japonês
song-language-ko = Coreano
song-language-zh = Chinês
song-language-id = Indonésio
song-language-la = Latim
songs-added = { $package }: { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
 } na lista
songs-samples-removed = As músicas de exemplo foram removidas
songs-samples-not-removed = Não foi possível remover as músicas de exemplo: { $error }
folder-cannot-create = Não foi possível criar { $folder }: { $error }
folder-none = Este sistema não tem pasta de dados para os pacotes

## Abrir um arquivo solto na janela

open-cannot-open = Não foi possível abrir { $name }: { $error }
open-no-folder = Não foi possível adicionar { $name }: este sistema não tem pasta de pacotes
open-name-taken = Não foi possível adicionar { $name }: { $folder } já tem 32 arquivos de outros pacotes com o nome dele
open-cannot-copy = Não foi possível adicionar { $name } a { $folder }: { $error }

## Uma biblioteca de músicas escolhida na página de administração: por que não foi
library-not-an-address = { $address } não é um endereço.
library-unreachable = A biblioteca de músicas em { $address } não está respondendo.
library-not-a-library = { $address } não é uma biblioteca de músicas.
library-not-the-one = Outra biblioteca de músicas responde em { $address }.
library-password-needed = A biblioteca de músicas pede a senha de leitura.
library-wrong-password = Essa não é a senha de leitura da biblioteca de músicas.
library-too-many-tries = Senhas erradas demais. Espere um minuto e tente de novo.
library-failed = Não foi possível usar a biblioteca de músicas: { $error }
library-failed-no-folder = Este aparelho não tem uma pasta onde guardar as músicas de uma biblioteca.

## A biblioteca de músicas escolhida na tela: a lista Biblioteca de músicas das Configurações

library-list-title = Biblioteca de músicas
# A primeira linha, sem biblioteca em uso.
library-list-none = Nenhuma biblioteca de músicas
# A primeira linha, com uma biblioteca em uso: deixa de usá-la.
library-list-leave = Deixar de usar { $name }
# Sobre as bibliotecas encontradas na rede de casa: um título, enquanto nenhuma foi encontrada e depois.
library-list-looking = Procurando na rede de casa…
library-list-found = Na rede de casa
# Uma biblioteca encontrada na rede de casa: o nome e o endereço dela.
library-list-library = { $name } · { $address }
# Uma biblioteca com senha de leitura, que é escolhida na página de administração.
library-list-locked = { $name } · senha de leitura
library-list-asking = Perguntando a { $name }…
library-list-on-the-page = { $name } tem senha de leitura: escolha-a na página de administração, de um celular ou computador, onde a senha é digitada
library-list-hint = Um computador rodando a biblioteca de músicas guarda pacotes para todos os aparelhos · Enter escolhe · Esc fecha
library-list-hint-touch = Um computador rodando a biblioteca de músicas guarda pacotes para todos os aparelhos
# Dito quando uma biblioteca é escolhida na tela, ou deixada.
notice-library-chosen = Usando a biblioteca de músicas { $name }: as músicas dela estão sendo copiadas
notice-library-left = Deixou de usar a biblioteca de músicas { $name }
folder-cannot-open = Não foi possível abrir { $folder }: { $error }
# F11 com Tocar de fora desligado: não há página para abrir.
api-page-off = Nenhuma página para abrir: Tocar de fora está desligado
api-page-cannot-open = Não foi possível abrir { $address }: { $error }
songs-cannot-play = Não foi possível tocar { $name }: { $error }
open-not-song = Não foi possível abrir { $name }: não é um pacote nem uma música

## Um arquivo escolhido na lista de músicas, com as notas antes de abrir

pick-play = Para tocar junto: { $score } de 10
pick-sing = Para cantar junto: { $score } de 10
pick-sing-none = Para cantar junto: sem letra
pick-open = Abrir
pick-another = Escolher outro arquivo

## A pasta de arquivos soltos

song-folder-title = Músicas de uma pasta
song-folder-choose = Escolher uma pasta…
song-folder-close = Fechar a pasta
song-folder-opened = { $folder }: { $count ->
    [0] { $count } músicas
    [one] { $count } música
   *[other] { $count } músicas
}
song-folder-empty = Nenhum arquivo MIDI ou KAR em { $folder }
songs-no-folder = Nenhuma pasta aberta: escolha uma em Pasta.

## A linha de estado

status-count-in = Contagem { $beat }
notice-try-again = Tentar de novo

## As partes e as pistas

parts-reset-confirm = Clique em Zerar de novo (ou aperte R) para zerar todas as partes
parts-reset-confirm-touch = Toque em Recomeçar de novo para zerar todas as partes
lanes-remove-confirm = Clique em Remover a pista de novo para remover a pista { $letter } e suas configurações
lanes-remove-confirm-touch = Toque em Remover a pista de novo para remover a pista { $letter } e suas configurações
parts-reset = Partes zeradas
parts-curated = Partes curadas
parts-by-channel = Partes por canal
parts-cannot-switch = Não foi possível trocar as partes: { $error }
parts-loose-by-channel = As partes de um arquivo solto já são por canal
lanes-no-part = Não há parte { $part }
lanes-alone = A parte { $part } já está sozinha na pista
lanes-at-most = No máximo { $count } pistas
lanes-arrange-two = Para organizar, mostre duas pistas ou mais
lanes-naming = Nome da pista { $lane }: Enter guarda, Esc desiste
lanes-naming-touch = Nome da pista { $lane }: Return ou um toque fora guarda

## O que uma tecla ou um botão acabou de fazer

notice-click-volume = Volume do clique { $percent }%
notice-screen-on-never = A tela apaga como o aparelho manda
notice-screen-on-playing = A tela fica ligada enquanto uma música toca
notice-screen-on-always = A tela fica ligada
notice-part-timelines-on = Linha do tempo das partes
notice-part-timelines-off = Linha do tempo das partes oculta
notice-drums-always = Pads de bateria sempre à vista
notice-drums-with-part = Pads de bateria só sob a grade de todas as partes
notice-loop-a = A em { $at }: aperte B para fechar a repetição
notice-loop-a-touch = A em { $at }: Terminar aqui fecha a repetição
notice-loop-a-first = Marque o A primeiro (A), depois o B
notice-loop-b-after-a = O B tem de vir depois do A
notice-metronome-on = Metrônomo ligado
notice-metronome-off = Metrônomo desligado
notice-count-in-on = Contagem ligada
notice-count-in-off = Contagem desligada
notice-wait-on = Esperando por você na pista { $lane }
notice-wait-off = Sem esperar
notice-wait-needs-input = Esperar por você precisa de uma entrada MIDI
notice-wait-no-lane = Esperando por você: nenhuma pista de notas para esperar
notice-wait-octaves-exact = Esperando cada nota na sua própria oitava
notice-wait-octaves-near = Esperando cada nota na sua oitava, ou uma acima ou abaixo
notice-wait-octaves-any = Esperando cada nota em qualquer oitava
notice-wait-chord-quick = As teclas de um acorde podem vir com um segundo entre elas
notice-wait-chord-steady = As teclas de um acorde podem vir com dois segundos entre elas
notice-wait-chord-slow = As teclas de um acorde podem vir com três segundos entre elas
notice-wait-doubles-all = Todas as teclas de um acorde são necessárias
notice-wait-doubles-no-bass = O baixo dobrado de um acorde pode ficar de fora
notice-wait-doubles-one = Uma tecla de cada nota de um acorde basta
notice-wait-lane = A música espera na pista { $lane }
notice-wait-on-both = Esperando pelas duas mãos, nas pistas { $lane } e { $second }
notice-wait-lanes = A música espera nas pistas { $lane } e { $second }
notice-wait-one-hand = Esperando por uma mão, na pista { $lane }
notice-wait-input-lost = A entrada MIDI sumiu: pausado onde a música esperava
notice-no-lyrics = Esta música não tem letra
notice-lyrics-on = Letra ligada
notice-lyrics-two-lines-on = Letra em duas linhas ligada
notice-lyrics-two-lines-off = Letra em uma linha
notice-lyrics-top = Letra no topo
notice-lyrics-bottom = Letra no rodapé
notice-sheet-size-small = Letras da folha de cifras pequenas
notice-sheet-size-medium = Letras da folha de cifras médias
notice-sheet-size-large = Letras da folha de cifras grandes
notice-chords-on = Cifras sobre a letra ligadas
notice-chords-off = Cifras sobre a letra desligadas
notice-no-chords = Esta música não marca acordes
notice-chords-part = Acordes sobre a letra da parte dos acordes
notice-no-chord-part = Nenhuma parte desta música toca acordes
notice-chord-part = Parte dos acordes: { $part }
notice-roll-chords = Acordes nas pistas: { $value }
notice-beat-lines-on = Linhas dos tempos ligadas
notice-beat-lines-off = Linhas dos tempos desligadas
notice-hit-line-on = Linha de toque ligada: toque quando a nota a cruza
notice-hit-line-off = Linha de toque desligada: toque quando a nota chega às teclas
notice-staff-line-quarter = Linha de toque da pauta a um quarto da pista
notice-staff-line-third = Linha de toque da pauta a um terço da pista
notice-staff-line-half = Linha de toque da pauta no meio da pista
notice-every-grid-on = Todas as partes: um quadro por tipo de instrumento
notice-grid-speed-on = Os quadros e as linhas caem tão rápido quanto uma pista
notice-grid-speed-off = Os quadros e as linhas mostram toda a antecipação
notice-grid-drums-on = Bateria na grade: um quadro com as batidas caindo
notice-grid-drums-off = Bateria na grade: uma fileira de pads
notice-seek-timeline-on = Linha do tempo mostrada sob a barra
notice-seek-timeline-off = Linha do tempo ocultada sob a barra
notice-parts-band-on = Faixa de partes mostrada sobre o Palco
notice-parts-band-off = Faixa de partes oculta
notice-every-grid-off = Todas as partes: uma pista
notice-last-chord-on = Último acorde no canto das pistas ligado
notice-last-chord-off = Último acorde no canto das pistas desligado
notice-played-chord-on = Acorde que você toca nomeado acima das teclas
notice-played-chord-off = Acorde que você toca sem nome
notice-chord-split = Mão esquerda abaixo de { $key }
notice-input-keyboard-on = O seu teclado no pé da tela
notice-input-keyboard-off = O seu teclado não mostrado
notice-input-size = O seu teclado: { $size }
midi-keyboard-size = { $keys } teclas, de { $first } a { $last }
notice-note-timing = Tempo das notas { $ms } ms
notice-lyrics-off = Letra desligada
notice-note-names-on = Nomes das notas ligados
notice-note-names-off = Nomes das notas desligados
notice-repeated-named = Notas repetidas com nome
notice-first-named = Só a primeira das notas repetidas com nome
notice-fit-section = Teclas se ajustam ao trecho tocado
notice-fit-song = Teclas se ajustam à música toda
notice-colors = Cores { $scheme }
notice-soft-colors-on = Cores mais suaves ligadas
notice-soft-colors-off = Cores mais suaves desligadas
notice-note-strength-on = Força das notas ligada
notice-note-strength-off = Força das notas desligada
notice-dim-sounding-on = Notas tocadas escurecidas
notice-dim-sounding-off = Notas tocadas em cor plena
notice-bends-on = Bends mostrados
notice-bends-off = Bends ocultos
notice-bend-join-on = Notas curvadas unidas
notice-bend-join-off = Notas curvadas com seta
notice-chord-note-colors-on = Teclas dos acordes nas cores das notas
notice-chord-note-colors-off = Teclas dos acordes em azul
notice-neck-names-on = Nomes das notas no braço
notice-neck-names-off = Sem nomes das notas no braço
notice-staff-names-on = Nomes das notas na pauta
notice-staff-names-off = Sem nomes das notas na pauta
notice-staff-durations-on = Figuras rítmicas na pauta
notice-staff-durations-off = Durações como linhas na pauta
notice-staff-note-colors-on = Notas da pauta nas cores das notas
notice-staff-note-colors-off = Notas da pauta em azul
notice-chord-bass-on = Baixo dos acordes mostrado
notice-chord-bass-off = Baixo dos acordes escondido
notice-chord-name-colors-on = Nomes de acordes na cor da tônica
notice-chord-name-colors-off = Nomes de acordes em azul
notice-instruments-translated = Nomes dos instrumentos em português
notice-instruments-original = Nomes dos instrumentos no original, em inglês
notice-api-port-busy = Tocar de fora está desligado: a porta { $port } está em uso
notice-api-this-device = Tocar de fora: este aparelho, na porta { $port }
notice-api-home-network = Tocar de fora: a rede de casa, em { $address }
notice-api-off = Tocar de fora está desligado
notice-api-password = A senha da página agora é a sua
notice-api-new-code = Um novo código: todo navegador e controle remoto o pede de novo
# A MIDI or KAR file sent from another device, opened.
api-song-opened = Aberto: { $file }

## The card that says how to reach the app from the home network

api-card-title = Abra o PianoMachine num celular ou num computador
# The code the page asks for, in two groups of three digits.
api-card-code = Código: { $code }
api-card-password = Senha: a sua, escolhida na página
api-card-new-code = Novo código
api-card-hint = Na mesma rede, abra o endereço, ou aponte a câmera do celular para um dos códigos; a página pede o código uma vez. Para baixo, depois Enter: um novo código
# Sob os dois códigos QR do cartão: o da página, depois o que faz do app num celular um controle remoto.
api-card-for-browser = A página, para um navegador
api-card-for-app = O PianoMachine num celular ou tablet, como controle remoto

## O controle remoto de outro app: digitar onde ele está, e o que o controle diz

remote-connect-title = Controlar outro PianoMachine
# The address being typed, as the other app's address card shows it.
remote-connect-address = Endereço: { $address }
# The code being typed: the six digits on the other app's address card, or the password chosen on its page.
remote-connect-code = Código: { $code }
remote-connect-go = Conectar
remote-connect-cancel = Cancelar
remote-connect-hint = Digite o endereço e o código que o botão Pelo celular do outro app mostra · Enter conecta · Esc fecha
remote-connect-hint-touch = Digite o endereço e o código que o botão Pelo celular do outro app mostra
remote-connect-no-address = Digite o endereço do outro app, como 192.168.1.5:7370
remote-connect-code-short = O código são os seis dígitos do cartão, ou a senha escolhida na página
remote-connect-looking = Procurando na rede de casa…
remote-connect-found = Na rede de casa
remote-connect-app = { $name } · { $address }
remote-connect-type-code = Digite o código que o botão Pelo celular de { $name } mostra
remote-connect-hint-found = Escolha um app encontrado, ou digite um endereço e seu código · Enter conecta · Esc fecha
remote-connect-hint-found-touch = Escolha um app encontrado, ou digite um endereço e seu código
remote-connecting = Conectando a { $address }…
# Why the other app cannot be reached, said while the remote tries again by itself.
remote-trying-again = { $why } Tentando de novo…
remote-away = O PianoMachine em { $address } não responde.
remote-late = O PianoMachine em { $address } demorou demais para responder.
remote-wrong-code = O PianoMachine em { $address } recusou o código.
remote-too-many-tries = Códigos errados demais: espere um minuto.
remote-no-song = Nenhuma música está aberta.
remote-local-only = Isso só funciona no aparelho do próprio app.
# The app refused a command with an error this build does not know: its code.
remote-refused = O app recusou ({ $code }).
remote-retry = Tentar de novo
remote-leave = Sair
# Under the other app's name on its song list: its address, then how many songs it has
# (songs-subtitle's words).
remote-songs-subtitle = { $address } · { $library }
remote-songs-loading = Pedindo as músicas…
remote-songs-none = Ainda não há músicas nesse PianoMachine: mande-as pela tela dele ou pela página dele.
remote-songs-keys = Digite para buscar  Setas escolher  Enter abrir  Ctrl+D estrela  Ctrl+Esq/Dir filtro  Ctrl+Cima/Baixo idioma das músicas  Esc sair
remote-reset-confirm = Clique em Recomeçar de novo para zerar todas as partes

## O idioma

language-title = Mostrar o PianoMachine em
language-system = Idioma do sistema: { $language }
language-chosen = O PianoMachine agora está em português
list-hint = Cima/Baixo escolher   Enter ou clique para pegar   Esc fechar
list-hint-touch = Toque para pegar   Toque fora para fechar

## Uma versão nova, oferecida sobre a lista de músicas, e as respostas de Procurar agora

update-title = Saiu o PianoMachine { $version } (você tem o { $current })
update-download = Baixar
update-open-page = Abrir a página da versão
update-skip = Pular esta versão
update-later = Depois
update-latest = O PianoMachine { $version } é a versão mais nova
update-failed = Não foi possível procurar uma versão nova
update-found-elsewhere = Saiu o PianoMachine { $version }: a lista de músicas oferece
update-open-failed = Não foi possível abrir { $address }
update-version = Esta é a versão { $version }
update-version-checking = Esta é a versão { $version }; procurando…

## A lista de configurações: o que se muda menos, e a pasta das visões

settings-off = desligado
settings-roll-chords-chart = a cifra da música
settings-roll-chords-part = a parte dos acordes
settings-chord-part-auto = Automática: { $part }
settings-chord-part-none = Nenhuma encontrada
settings-roll-chords-detected = detectados por parte
settings-roll-chords-struck = detectados por parte, onde são tocados

## O som e o banco de sons

audio-stopped = O dispositivo de áudio parou ({ $reason }); aperte Espaço para tentar de novo
audio-stopped-touch = O dispositivo de áudio parou ({ $reason }); Tocar tenta de novo
audio-still-lost = Ainda sem som: { $reason }
audio-back = O som voltou
audio-lost = Sem som: { $reason }
bank-none = Nenhum banco de sons escolhido
bank-cannot-load = Não foi possível carregar o banco de sons { $path }: { $error }
bank-bundled-failed = O { $bank } que vem junto não carregou: { $error }
bank-refused = O banco de sons foi recusado: { $error }
bank-download-refused = { $bank } recusado: { $error }
bank-now-playing = Agora tocando com o { $bank }
bank-bundled-for-now = Tocando com o { $bank } que vem junto, por enquanto
bank-bundled-advice = Tocando com o { $bank } que vem junto; o Colombo soa melhor
bank-next-start = O { $bank } será baixado na próxima vez que o app abrir
bank-offer-line = { $bank }, { $size } MB
bank-loading = Carregando o { $bank }…
bank-question = Baixar o banco de sons { $bank } ({ $size } MB)? Ele soa melhor que o que vem com o app.
bank-question-download = Baixar
bank-question-not-now = Agora não
bank-question-later = Baixe depois em Som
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
midi-level = Nível MIDI { $percent }%: as partes da música enviadas nesse volume ao dispositivo
midi-level-no-output = Nível MIDI { $percent }%: escolha uma saída MIDI com O
midi-list-out = Tocar a música em
midi-list-out-none = Sintetizador embutido
midi-list-out-also = … e acender as teclas tocadas nele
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
tag-midi-level = Nível { $percent }%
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
views-hint-rename = Digite o nome   Enter confirma   Esc cancela
views-hint-delete = Pressione Delete de novo (ou clique com o botão direito) para apagar “{ $name }”
views-hint-empty = Enter ou clique escolhe   Esc fecha
views-hint-empty-touch = Toque escolhe   Toque fora fecha
views-hint = Enter ou clique aplica   1–9 aplicam   F2 renomeia   Delete ou botão direito apaga   Esc fecha
views-hint-touch = Toque aplica a visão   Toque fora fecha
views-hint-tv = A visão escolhida volta   As visões se fazem e se mudam pelo celular ou pelo computador
views-hint-empty-tv = Nenhuma visão salva ainda: elas se fazem pelo celular ou pelo computador, com Pelo celular na lista de músicas
views-moving-title = { $count ->
    [0] A pasta antiga tem visões de { $count } músicas
    [one] A pasta antiga tem visões de { $count } música
   *[other] A pasta antiga tem visões de { $count } músicas
 }
views-moving-append = Trazê-las, mantendo as visões desta pasta e somando as antigas
views-moving-overwrite = Trazê-las, substituindo as visões desta pasta onde forem diferentes
views-moving-leave = Deixá-las na pasta antiga
views-moving-hint = { $count ->
    [0] { $count } delas diferem das desta pasta
    [one] { $count } delas difere das desta pasta
   *[other] { $count } delas diferem das desta pasta
 }
views-import-title = { $count ->
    [0] { $count } músicas têm outras visões aqui
    [one] { $count } música tem outras visões aqui
   *[other] { $count } músicas têm outras visões aqui
 }
views-import-append = Somar: manter as visões daqui e acrescentar as importadas
views-import-overwrite = Substituir: trocar as visões daqui pelas importadas
views-import-cancel = Cancelar: não importar nada
views-import-hint = { $new ->
    [0] { $new } músicas novas e { $same } iguais são importadas de qualquer forma
    [one] { $new } música nova e { $same } iguais são importadas de qualquer forma
   *[other] { $new } músicas novas e { $same } iguais são importadas de qualquer forma
 }
views-none-kept = As visões das músicas estão desligadas nesta execução
views-no-hash = O arquivo desta música não é conhecido, então ela não tem visões
views-cannot-save = Não foi possível salvar as visões: { $error }
views-saved-changes = Mudanças salvas em “{ $name }”
views-saved-new = “{ $name }” salva: F2 a renomeia
views-saved-new-touch = “{ $name }” salva
views-applied = Visão “{ $name }”
views-applied-missing = { $count ->
    [0] Visão “{ $name }”: { $count } das suas partes não estão nesta música
    [one] Visão “{ $name }”: uma das suas partes não está nesta música
   *[other] Visão “{ $name }”: { $count } das suas partes não estão nesta música
 }
views-delete-confirm = Pressione Delete de novo (ou clique com o botão direito) para apagar “{ $name }”
views-deleted = “{ $name }” apagada
views-renamed = Visão renomeada: “{ $name }”
views-folder-now = Pasta das visões: { $folder }
views-exported = { $count ->
    [0] Visões de { $count } músicas exportadas para { $folder }
    [one] Visões de { $count } música exportadas para { $folder }
   *[other] Visões de { $count } músicas exportadas para { $folder }
 }
views-cannot-export = Não foi possível exportar as visões: { $error }
views-nothing-to-import = Nenhuma visão para importar em { $folder }
views-cannot-read = Não foi possível ler { $folder }: { $error }
views-left-in-old = As visões da pasta antiga ficam onde estão
views-nothing-imported = Nada importado
views-imported-appended = { $new ->
    [0] Visões: { $new } músicas novas, { $changed } somadas, { $same } iguais
    [one] Visões: { $new } música nova, { $changed } somadas, { $same } iguais
   *[other] Visões: { $new } músicas novas, { $changed } somadas, { $same } iguais
 }
views-imported-overwritten = { $new ->
    [0] Visões: { $new } músicas novas, { $changed } substituídas, { $same } iguais
    [one] Visões: { $new } música nova, { $changed } substituídas, { $same } iguais
   *[other] Visões: { $new } músicas novas, { $changed } substituídas, { $same } iguais
 }
views-not-views = { $count ->
    [0] , { $count } arquivos que não são de visões
    [one] , { $count } arquivo que não é de visões
   *[other] , { $count } arquivos que não são de visões
 }
views-cannot-bring = Não foi possível trazer as visões: { $error }
views-share = Mostrar estas visões como código QR…
views-share-showing = Visões de “{ $title }”: { $count ->
    [0] { $count } visões
    [one] { $count } visão
   *[other] { $count } visões
 }
views-share-too-large = Estas visões são demais para um código QR
views-received = { $count ->
    [0] Recebidas { $count } visões de “{ $title }”
    [one] Recebida { $count } visão de “{ $title }”
   *[other] Recebidas { $count } visões de “{ $title }”
 }
views-received-same = Este aparelho já tem estas visões de “{ $title }”
views-received-kept = { $count ->
    [0] Guardadas { $count } visões de uma música que não está neste aparelho: elas aparecem quando a música estiver aqui
    [one] Guardada { $count } visão de uma música que não está neste aparelho: ela aparece quando a música estiver aqui
   *[other] Guardadas { $count } visões de uma música que não está neste aparelho: elas aparecem quando a música estiver aqui
 }

favorites-first-folder = Favoritas
favorites-title = Pastas de favoritas
favorites-new-folder = Nova pasta…
favorites-hint = Enter ou clique põe a música ou a tira   Esc fecha
favorites-hint-touch = Toque põe a música ou a tira   Toque fora fecha
favorites-hint-naming = Digite o nome   Enter confirma   Esc cancela
favorites-hint-naming-touch = Digite o nome   Return ou um toque fora confirma
favorites-hint-delete = Apagar mais uma vez apaga “{ $name }”: as músicas só saem dela
favorites-added = Posta em “{ $name }”
favorites-removed = Tirada de “{ $name }”
favorites-deleted = Pasta “{ $name }” apagada
favorites-last-folder = A última pasta não pode ser apagada
favorites-made = Pasta “{ $name }” criada
favorites-renamed = Pasta renomeada: “{ $name }”
favorites-exported = { $folders ->
    [0] { $folders } pastas
    [one] { $folders } pasta
   *[other] { $folders } pastas
 } ({ $songs ->
    [0] { $songs } músicas
    [one] { $songs } música
   *[other] { $songs } músicas
 }) exportadas para { $file }
favorites-cannot-export = Não foi possível exportar as favoritas: { $error }
favorites-cannot-read = Não foi possível ler { $file }: { $error }
favorites-not-ours = { $file } não é um arquivo de favoritas do PianoMachine
favorites-damaged = { $file } está danificado: nada foi importado
favorites-nothing-imported = Nada novo para importar: todas as pastas e músicas já estão aqui
favorites-imported = Importadas { $folders ->
    [0] { $folders } pastas novas
    [one] { $folders } pasta nova
   *[other] { $folders } pastas novas
 } e { $songs ->
    [0] { $songs } músicas
    [one] { $songs } música
   *[other] { $songs } músicas
 }, somadas às suas
favorites-share-showing = “{ $name }”: { $songs ->
    [0] { $songs } músicas
    [one] { $songs } música
   *[other] { $songs } músicas
 }
favorites-share-left-out = Leia-o com o app Câmera de um iPad ou de um iPhone. { $count ->
    [0] { $count } músicas ficam de fora: nenhum outro aparelho as encontraria
    [one] { $count } música fica de fora: nenhum outro aparelho a encontraria
   *[other] { $count } músicas ficam de fora: nenhum outro aparelho as encontraria
 }
favorites-share-empty = “{ $name }” não tem música que outro aparelho encontre
favorites-share-too-large = “{ $name }” tem músicas demais para um código QR: cabem cerca de 350
favorites-receive-title = Pôr { $songs ->
    [0] as { $songs } músicas
    [one] a { $songs } música
   *[other] as { $songs } músicas
} de “{ $name }” em qual pasta?
favorites-receive-new = Uma pasta nova, “{ $name }”
favorites-receive-hint = Enter ou clique as põe ali   Esc não põe nada
favorites-receive-hint-touch = Toque as põe ali   Toque fora não põe nada
favorites-received = { $songs ->
    [0] { $songs } músicas postas
    [one] { $songs } música posta
   *[other] { $songs } músicas postas
 } em “{ $name }”
favorites-received-nothing = “{ $name }” já tem todas as músicas desse código QR
favorites-imported-nothing-into = “{ $name }” já tem todas as músicas desse arquivo
favorites-no-folder = Essa pasta de favoritos não está mais aqui
folder-title = Pasta “{ $name }”
folder-share = Mostrar como código QR
folder-scan = Ler um código QR para esta pasta…
folder-export = Exportar esta pasta para um arquivo…
folder-import = Importar um arquivo para esta pasta…
folder-rename = Renomear
folder-delete = Apagar
folder-export-all = Exportar todas as pastas para um arquivo…
folder-import-all = Importar pastas de um arquivo…
folder-hint = Enter ou clique escolhe   F2 renomeia   Delete apaga   Esc fecha
folder-hint-touch = Toque escolhe   Toque fora fecha
favorites-received-missing = { $count ->
    [0] , e { $count } não estão neste aparelho
    [one] , e { $count } não está neste aparelho
   *[other] , e { $count } não estão neste aparelho
 }
favorites-received-none-here = Nenhuma música desse código QR está neste aparelho
share-done = Pronto
share-scan-hint = Num iPad ou num iPhone, leia-o com o app Câmera e toque no link
share-damaged = Esse código QR não pôde ser lido inteiro: nada foi somado
# O segundo código do cartão do endereço, aberto: o app a controlar no endereço.

# Reading a code off the computer's camera, from the favorites list and the Views list.
scan-open = Ler um código QR com a câmera…
scan-title = Ler um código QR
scan-cancel = Cancelar
scan-hint = Mostre à câmera o código do outro aparelho
scan-hint-waiting = Esperando a permissão para usar a câmera
scan-hint-not-ours = Esse código não é do PianoMachine
scan-hint-unreadable = Esse código não pode ser lido inteiro: de um PianoMachine mais novo?
scan-no-camera = Nenhuma câmera foi encontrada
scan-camera-failed = A câmera não pode ser aberta: { $error }
scan-refused = O PianoMachine não pode usar a câmera: permita nas configurações de privacidade do sistema
