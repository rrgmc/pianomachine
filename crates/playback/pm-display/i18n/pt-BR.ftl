# O que a tela do PianoMachine diz, em português do Brasil. Veja `src/words.rs` e `en.ftl`.

## A moldura: a linha do título e a barra de baixo

frame-songs = Músicas
frame-parts = Partes
frame-practice = Prática
frame-view = Exibição
frame-settings = Configurações
frame-speed = { $percent }%
frame-loop = Repetir
frame-loop-from = Repetir { $from }-
frame-loop-span = Repetir { $from }-{ $to }

## A lista de partes

screen-part = Parte
screen-part-range = Parte  ({ $first }-{ $last } de { $count })
screen-box-play = Tocar (Shift+clique: próximo rolo)
screen-box-mute = Mudo
screen-box-solo = Solo
screen-reset = Zerar
screen-reset-armed = Certeza?
screen-play-all = Tocar tudo
screen-view = Visão: { $name }

## Um rolo estreito demais

screen-too-narrow-long = Estreito demais: alargue a janela
screen-too-narrow-short = Estreito demais

## Os esquemas de cores

scheme-pitch-label = Nota
scheme-part-label = Parte
scheme-pitch-name = por nota
scheme-part-name = por parte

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

## Fontes

font-ttf-failed = Sem fontes: o SDL_ttf falhou: { $error }
font-none = Nenhuma fonte do sistema encontrada; defina PM_FONT com um arquivo .ttf
