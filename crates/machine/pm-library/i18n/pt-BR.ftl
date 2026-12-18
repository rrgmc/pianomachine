# A página da biblioteca de músicas, em português do Brasil: as mesmas chaves de `en.ftl`. Um
# espaço a preencher é escrito `%nome%`, que o script da página preenche.

page-title = Biblioteca de músicas
js-unreachable = A biblioteca de músicas não está respondendo. Ela ainda está aberta?

## As abas
tab-library = Biblioteca
tab-songs = Músicas

## O código
login-title = O código ou a senha
login-hint = Digite a senha escolhida nesta página ou, se nenhuma foi, os seis dígitos que a biblioteca de músicas mostrou ao abrir: no console, no log, ou nesta página aberta no computador em que ela roda. Este navegador guarda o que você digitar.
login-send = Continuar

## A aba Biblioteca
about-title = Esta biblioteca
about-counts = %packages% pacotes, %songs% músicas.
about-addresses = Um PianoMachine na rede de casa a encontra em:
about-code = Código:
about-code-hint = Mostrado só no computador em que a biblioteca roda. Digite-o em outro aparelho para mudar a biblioteca de lá.
about-version = Versão %version%
name-title = O nome
name-save = Renomear
name-saved = Renomeada.
read-title = Quem pode ler
read-opened = Qualquer um na rede de casa pode ler as músicas desta biblioteca.
read-closed = Ler pede a senha de leitura. Um PianoMachine a pede uma vez.
read-new = Nova senha de leitura
read-set = Definir a senha de leitura
read-set-done = A senha de leitura está definida. Cada PianoMachine que usa esta biblioteca a pede de novo.
read-open = Abrir a leitura de novo
read-open-done = Qualquer um na rede de casa pode ler esta biblioteca de novo.

## Quem pode mudar: o código que a biblioteca criou, ou uma senha do dono
password-title = Quem pode mudá-la
password-made = Quem tem o código que esta biblioteca criou.
password-made-hint = Seis dígitos, mostrados quando a biblioteca abre. Escolha aqui uma senha sua no lugar dele.
password-own = Quem tem a senha que você escolheu.
password-own-hint = Esqueceu? Abra esta página no computador da biblioteca, que não pede nenhuma, e escolha outra. Ou rode pm-library --reset-password lá e abra a biblioteca de novo.
password-new = Nova senha
password-again = A mesma de novo
password-rules = Pelo menos 4 letras, dígitos ou sinais, sem espaço nem acento
password-mismatch = As duas senhas não são iguais
password-set = Trocar
password-set-done = Senha trocada: todo outro navegador e Package Builder a pede.

## Iniciar ao entrar
autostart-title = Iniciar quando eu entrar
autostart-hint = Inicia esta biblioteca no seu ícone na barra sempre que você entra no computador dela, para que esteja lá para todo PianoMachine sem precisar ser iniciada à mão.
autostart-on = Ligado
autostart-off = Desligado
autostart-approval = O macOS está esperando por você: permita o PM Library em Ajustes do Sistema, em Geral, Itens de Início.

## A aba Músicas
songs-send = Enviar pacotes
songs-send-hint = Pacotes (.pmpkg): escolha-os ou solte-os aqui. Cada PianoMachine que usa esta biblioteca os recebe.
songs-add = Adicionar pacotes
songs-pick = Escolher arquivos
songs-sending = Enviando…
songs-none = Esta biblioteca ainda não tem pacotes.
songs-row = %songs% músicas · %version%
songs-remove = Tirar
songs-remove-sure = Tirar de todos os aparelhos?

## Recusas, pelo código
error-bad-request = Não foi possível ler isso. Tente de novo.
error-code-needed = Digite o código ou a senha da biblioteca.
error-wrong-code = Isso não está certo.
error-too-many-tries = Tentativas erradas demais. Espere um minuto e tente de novo.
error-forbidden = A biblioteca de músicas recusou isso a partir desta página.
error-local-only = Isso só se muda no computador da própria biblioteca.
error-not-found = A biblioteca de músicas não conhece isso.
error-unknown = Isso não está mais na biblioteca de músicas.
error-not-taken = Só pacotes (.pmpkg) podem ser enviados.
error-too-large = Esse arquivo é maior do que a biblioteca de músicas aceita.
error-no-song = Uma biblioteca de músicas não tem música aberta.
error-rejected = A biblioteca de músicas não pôde aceitar isso.
error-unavailable = A biblioteca de músicas não pode fazer isso agora. Tente de novo em um momento.
error-password-needed = Isso pede a senha de leitura.
error-internal = Algo deu errado na biblioteca de músicas.
