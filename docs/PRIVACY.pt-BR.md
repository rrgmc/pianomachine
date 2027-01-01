# Política de privacidade

[English](PRIVACY.md) | **Português (Brasil)**

Esta política vale para o aplicativo PianoMachine para iPhone e iPad, e para celulares, tablets e
televisores Android.

## O que o aplicativo coleta

Nada. O aplicativo não tem contas, anúncios nem estatísticas de uso. Ele não envia ao desenvolvedor
nenhum dado sobre você ou suas músicas.

## O que fica no seu aparelho

- **Suas músicas**: os pacotes que você instala e cópias dos arquivos MIDI e KAR que você abre com o
  aplicativo.
- **Suas configurações**, como o idioma, o banco de sons e como estão as partes de cada música.
- **Suas listas**: seus favoritos e as últimas músicas que você tocou.
- **O código da sua rede de casa**, se você usa as funções abaixo: o código ou a senha que outros
  aparelhos informam para acessar este, e os códigos dos outros aparelhos que você controla.

Desinstalar o aplicativo apaga tudo isso. Se o backup do próprio Android estiver ligado, o Android
pode copiar os dados do aplicativo para a sua conta do Google, sem os códigos da sua rede de casa
e sem o banco de sons que o aplicativo baixou. Você liga ou desliga esse backup nas configurações do
Android, e a política de privacidade do Google vale para ele.

No iPhone ou iPad, um backup no iCloud ou no seu computador guarda os dados do aplicativo, como os de
qualquer outro, com os códigos da sua rede de casa e sem o banco de sons que o aplicativo baixou. Você liga ou desliga o backup do iCloud
nos ajustes do aparelho, e a política de privacidade da Apple vale para ele.

## Uso da internet

- **Banco de sons.** Na primeira vez que o aplicativo abre, ele pergunta se deve baixar do GitHub um
  banco de sons gratuito de cerca de 240 MB. Ele só baixa o banco se você aceitar. Você também pode
  baixar o banco depois, nas Configurações.
- **Novas versões.** Se você instalou o aplicativo pelo GitHub, ele pergunta ao GitHub, no máximo uma
  vez por dia, se há uma versão mais nova. Você pode desligar isso nas Configurações. Uma cópia
  instalada pelo Google Play, pela App Store ou pelo TestFlight nunca pergunta.

O pedido de versão nova leva o nome e a versão do aplicativo. Como em qualquer página que você abre, o
GitHub vê o endereço de internet (endereço IP) de onde vem cada pedido, e vale a
[declaração de privacidade do GitHub](https://docs.github.com/pt/site-policy/privacy-policies/github-general-privacy-statement).

## Uso da rede de casa

Estas funções ligam os seus próprios aparelhos entre si, sem enviar nada à internet. A conexão dentro
da sua rede não é criptografada.

- **Tocar de fora.** Um celular ou um computador da sua rede pode enviar músicas ao aplicativo e
  controlá-lo. Isso fica desligado até você ligar nas Configurações, exceto em um televisor, onde já
  vem ligado. Enquanto está ligado, o aplicativo anuncia na sua rede o nome do aparelho e a versão do
  aplicativo. Outro aparelho precisa informar o código antes de fazer qualquer coisa.
- **Controle remoto.** Quando você abre essa tela, o aplicativo procura na sua rede outros aparelhos
  com o PianoMachine. Quando você controla um deles, o aplicativo envia a ele os seus comandos e o
  código dele.
- **Biblioteca de músicas.** Se você escolhe uma biblioteca de músicas em um computador seu, o
  aplicativo copia as músicas dela para o seu aparelho.

## Permissões

No Android:

- **Internet e rede** (o Android concede sem perguntar): para os usos acima.
- **Dispositivos por perto** (Android 12 e mais novos): para encontrar e conectar um teclado MIDI
  Bluetooth. O aplicativo só pede quando você toca em MIDI Bluetooth nas Configurações.
- **Localização** (só no Android 11 e mais antigos): essas versões do Android a pedem antes que
  qualquer aplicativo procure aparelhos Bluetooth. O aplicativo nunca lê a sua localização.

No iPhone ou iPad, o sistema pergunta a você antes do primeiro uso de cada uma destas:

- **Rede local**: para as funções da rede de casa acima.
- **Bluetooth**: para encontrar e conectar um teclado MIDI Bluetooth.

O aplicativo não tem permissão para acessar suas fotos, arquivos, contatos, câmera ou microfone. Ele
lê só os arquivos e as pastas que você escolhe ou abre com ele. Quando você compartilha favoritos ou a
configuração de uma música por QR code, o código contém só isso, e é o outro aparelho que o lê.

## Crianças

O aplicativo não é voltado a crianças e não coleta dados de ninguém.

## Mudanças e contato

Mudanças nesta política são publicadas nesta página, e o histórico fica no repositório. Para dúvidas,
abra uma issue em <https://github.com/rrgmc/pianomachine/issues>.
