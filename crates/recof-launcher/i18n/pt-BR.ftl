# ReCoF Launcher, português do Brasil.
#
# PRIMEIRO RASCUNHO: esta tradução ainda não foi revisada por uma pessoa
# falante nativa. Correções são muito bem-vindas:
# https://github.com/caixax/ReCoF-Launcher
#
# Estilo: frases simples, sem travessões nem meias-riscas.

app-name = ReCoF Launcher
app-tagline = Instalador e inicializador do ReCoF

## Botões e palavras que aparecem em todo lugar

button-next = Avançar
button-back = Voltar
button-cancel = Cancelar
button-close = Fechar
button-continue = Continuar
button-ok = OK
button-yes = Sim
button-no = Não
button-browse = Procurar...
button-retry = Tentar de novo
button-copy = Copiar
button-open-folder = Abrir pasta
button-finish = Concluir
button-skip = Pular
button-details = Detalhes
word-yes = sim
word-no = não
word-unknown = desconhecido

## Primeira execução: idioma

firstrun-language-title = Escolha seu idioma
firstrun-language-help = Você pode mudar isso depois nas configurações.
language-not-reviewed = Primeiro rascunho, ainda sem revisão de falante nativo
language-not-reviewed-notice = Esta tradução é um primeiro rascunho e ainda não foi revisada por uma pessoa falante nativa. Correções são bem-vindas.

## Primeira execução: do que se trata

intro-1-title = O que é o ReCoF
intro-1-body = O ReCoF é uma recompilação melhorada de Cry of Fear. Este inicializador o instala, mantém atualizado e o executa. O ReCoF e este inicializador são projetos separados do jogo em si.
intro-2-title = Sua cópia do Steam nunca é tocada
intro-2-body = O inicializador lê sua instalação do Steam e a copia para uma pasta que você escolher. Ele nunca escreve, apaga nem renomeia nada dentro da pasta do Steam, então Cry of Fear continua funcionando exatamente como agora e você pode voltar para ele quando quiser.
intro-3-title = Uma cópia à parte, e o seu progresso
intro-3-body = Como o ReCoF vive na própria cópia, ele precisa de espaço para o jogo inteiro, cerca de { $size }. Seus saves, configurações e desbloqueios podem ser trazidos da cópia do Steam durante a instalação, ou mais tarde pelo menu. Nada é copiado no sentido contrário.

## Encontrar o jogo

detect-title = Procurando Cry of Fear
detect-searching = Procurando sua instalação do Steam...
detect-found = Encontrado em { $path }
detect-not-found = Cry of Fear não foi encontrado
detect-not-found-help = Talvez o Steam não esteja instalado, ou o jogo esteja em uma pasta que o inicializador não enxerga. Escolha a pasta que contém cof.exe.
detect-pick-folder = Escolher a pasta do jogo
detect-pick-folder-help = A pasta que contém cof.exe
detect-library = Biblioteca do Steam: { $path }
detect-buildid-ok = Build { $buildid }, a que o ReCoF espera
detect-buildid-wrong = Esta é a build { $found }. O ReCoF foi feito para a build { $expected }. Pode não funcionar direito, e é de esperar que dê problemas.
detect-buildid-unknown = Não foi possível ler a build do Steam. Isso é normal para uma pasta escolhida à mão.
detect-size = { $files } arquivos, { $size }

## O que os arquivos acabaram sendo

detect-check-title = Conferindo os arquivos do jogo
detect-check-clean = Todos os arquivos conferem com a versão comercial 1.6a.
detect-check-notices = Alguns arquivos não são os da versão comercial 1.6a. Isso não impede a instalação: a cópia é sua e o ReCoF substitui esses arquivos de qualquer jeito. Está listado aqui para você saber o que está copiando.
verdict-retail = confere com a versão comercial
verdict-patched = versão comercial, com o patch de 4 GB aplicado
verdict-unknown = não é um arquivo que o inicializador conheça, SHA-256 { $sha256 }
verdict-missing = faltando
detect-unexpected-title = Programas a mais na pasta do jogo
detect-unexpected-help = A versão comercial de Cry of Fear não os inclui. Costumam vir de um patch da comunidade.
detect-mods-title = Modificações conhecidas

variant-cof-enhanced = a versão que o patch Cry of Fear Enhanced instala
mod-cof-enhanced = Cry of Fear Enhanced
mod-xash = substituição do motor por Xash3D
mod-xash-menu = menu do Xash3D
mod-bunnymod-xt = Bunnymod XT

## Onde instalar

install-title = Instalar o ReCoF
install-destination = Instalar em
install-destination-help = Uma pasta nova, fora do Steam. O ReCoF precisa de uma cópia completa do jogo.
install-size-line = A cópia precisa de { $size }. Em { $volume } há { $available } livres.
install-space-ok = Há espaço.
install-space-short = Não há espaço suficiente em { $volume }. Faltam { $missing }.
install-space-explain = Além da cópia, o inicializador reserva espaço para as últimas versões e para os backups de saves, para que você possa voltar atrás e para que uma atualização nunca comece sem saída.

dest-inside-steam = Essa pasta está dentro da pasta do Steam. O ReCoF precisa ficar fora, para que uma atualização do Steam nunca possa sobrescrevê-lo.
dest-inside-steamapps = Essa pasta está dentro do steamapps de uma biblioteca do Steam, onde o Steam gerencia os arquivos. Escolha outro lugar.
dest-protected = Essa pasta exige direitos de administrador e não é um bom lugar para um jogo. Escolha algo dentro dos seus próprios arquivos.
dest-is-vanilla = Essa é a cópia do jogo no Steam. O ReCoF vai em uma pasta separada.
dest-drive-root = Essa é a raiz de um disco. Escolha uma pasta dentro dele.
dest-not-empty = Essa pasta já contém { $entries } arquivos de outra coisa. Escolha uma pasta vazia ou uma nova.
dest-unusable = Esse caminho não pode ser usado.

## Instalando

install-copying = Copiando o jogo: { $current }
install-copying-counted = Copiando o jogo, { $done } de { $total }
install-applying = Aplicando o ReCoF { $version }
install-finishing = Finalizando
install-done = O ReCoF { $version } está instalado.
install-cancel-confirm = Parar a instalação? Tudo o que foi copiado até agora será apagado. Sua cópia do Steam não é afetada.
install-cancelled = A instalação foi cancelada e não deixou nada pela metade.
install-offer-import = Trazer meus saves, configurações e desbloqueios da cópia do Steam
install-offer-shortcuts = Criar um atalho na área de trabalho
install-release-title = O que será instalado
install-release-version = ReCoF { $version }
install-release-download = É baixado do GitHub e verificado pela assinatura antes de copiar qualquer coisa.
install-release-stored = Já baixado e verificado.
install-release-file = De { $name }
install-release-file-help = O manifesto assinado ao lado do zip é verificado antes de copiar qualquer coisa.
install-release-file-clear = Usar uma versão publicada
install-release-checking = Procurando a versão mais recente
install-release-offline = Não foi possível acessar o GitHub. Tente de novo ou instale a partir de um arquivo.
install-release-try-beta = Ainda não há nada publicado no canal estável. Testadores podem mudar para o beta.

## A tela principal

home-play = Jogar ReCoF
home-play-vanilla = Jogar o original
home-join = Entrar em um servidor
join-title = Entrar em um servidor
join-help = Abre o ReCoF e entra no servidor. Peça o endereço a quem hospeda; um servidor para jogadores do ReCoF exige o ReCoF 0.2.3 ou mais recente.
join-address = Endereço do servidor (IP ou nome, e a porta se não for 27015)
join-invalid = Isso não é um endereço de servidor.
join-button = Entrar
home-update-to = Atualizar para { $version }
home-play-without-update = Jogar sem atualizar
home-launcher-update-short = Inicializador { $version } disponível
home-no-install = O ReCoF ainda não está instalado
home-install-now = Instalar o ReCoF
home-checking = Procurando atualizações...
home-up-to-date = Tudo em dia
home-update-available = O ReCoF { $version } está disponível
home-launcher-update-available = Há uma versão nova do inicializador: { $version }
home-offline = Não foi possível acessar o GitHub. O inicializador funciona mesmo assim.

## Iniciar o jogo

launch-steam-not-running = O Steam não está aberto
launch-steam-not-running-help = Cry of Fear usa o Steam enquanto roda. Abra o Steam primeiro.
launch-open-steam = Abrir o Steam
launch-start-anyway = Iniciar mesmo assim
launch-sac = O Controle de Aplicativos Inteligentes do Windows está ativado.
launch-sac-help = Ele bloqueia programas sem assinatura, e os arquivos do ReCoF ainda não são assinados, então o jogo para com o erro 0xc0e90002. Para jogar o ReCoF, desative-o em Segurança do Windows, Controle de aplicativos e do navegador. Em algumas versões do Windows, ele só pode ser reativado redefinindo o Windows.
launch-open-sac = Abrir o Controle de Aplicativos Inteligentes
launch-starting = Iniciando o ReCoF...
launch-failed = Não foi possível iniciar o ReCoF.
launch-already-running = O ReCoF já está em execução.

launch-options-title = Opções de inicialização
launch-resolution = Resolução
launch-resolution-default = A que o jogo decidir
launch-windowed = Em janela
launch-widescreen = Tela panorâmica
launch-3dmenu = Menu 3D
launch-3dmenu-help = A versão comercial começa com o menu 3D desligado. Ligando-o, usa-se o menu animado original.
launch-extra-args = Argumentos extras
launch-extra-args-help = Passados para o cof.exe como estão. Deixe vazio se não souber do que precisa.
launch-preview = Linha de comando

launch-cvars-title = Opções do ReCoF
launch-cvars-none = Esta versão do ReCoF não traz opções próprias.
launch-cvars-from-release = Vêm da versão do ReCoF que você tem instalada.
launch-cvars-defaults = Voltar aos valores padrão
options-title = Opções
options-section-display = Tela
options-section-advanced = Avançado
options-group-other = Outras
options-group-gameplay = Jogabilidade
options-group-movement = Movimento
options-group-hud = HUD
options-group-input = Controles
options-group-performance = Desempenho
options-group-spray = Spray
options-group-crosshair = Mira
options-group-viewmodel = Modelo da arma
options-group-startup = Inicialização

## Atualizações

update-title = Atualizar
update-available-title = O ReCoF { $version } está disponível
update-installed-version = Você tem a { $version }
update-changelog = O que mudou
update-no-changelog = Esta versão não tem notas.
update-install = Atualizar agora
update-later = Depois
update-skip-version = Pular esta versão
update-launcher-ready = O inicializador { $version } está pronto
update-restart-now = Reiniciar agora
update-downloading = Baixando { $name }
update-verifying = Conferindo a assinatura e os hashes
update-extracting = Descompactando
update-applying = Aplicando a atualização
update-done = Atualizado para o ReCoF { $version }.
update-backup-first = Fazendo primeiro um backup dos seus saves
update-launcher-first = Esta versão do ReCoF precisa do inicializador { $needed } ou mais novo. Atualize o inicializador primeiro.
update-launcher-title = Atualização do inicializador
update-launcher-restart = O inicializador vai reiniciar para terminar a atualização.
update-from-file = Instalar a partir de um arquivo
update-from-file-help = Escolha um zip de versão. O manifesto assinado precisa estar ao lado dele.
changelog-note = Nota
changelog-tip = Dica
changelog-important = Importante
changelog-warning = Aviso
changelog-caution = Cuidado

channel-title = Canal de versões
channel-stable = Estável
channel-beta = Beta
channel-beta-help = O canal beta inclui pré-lançamentos. Espere problemas e guarde seus backups.

## Voltar atrás

rollback-title = Voltar para uma versão anterior
rollback-none = Nenhuma versão anterior foi guardada.
rollback-to = Voltar para { $version }
rollback-offer-backup = Restaurar os saves guardados antes daquela atualização
rollback-done = O ReCoF { $version } foi restaurado.

## Manutenção

maintain-title = Manutenção
maintain-verify = Verificar e reparar
maintain-verify-help = Calcula o hash de cada arquivo do ReCoF contra o manifesto e reescreve o que não bater.
maintain-backup = Backup dos saves
maintain-restore = Restaurar saves
maintain-import = Importar progresso da cópia do Steam
maintain-move = Mover a instalação
maintain-uninstall = Desinstalar
maintain-shortcuts = Atalhos
maintain-logs = Registros

verify-running = Conferindo { $done } de { $total }
verify-intact = Todos os arquivos batem.
verify-broken = { $count } arquivos não batem.
verify-repair = Repará-los
verify-repaired = { $count } arquivos foram reescritos.
verify-cannot-repair = A versão de onde esses arquivos vieram não está mais guardada. Reinstale ou atualize para reparar.

## Backups dos saves

backup-title = Backups dos saves
backup-what = São guardados: saves, configurações, desbloqueios e seus arquivos de configuração.
backup-create = Fazer backup agora
backup-created = Guardado em { $name }
backup-none = Ainda não há nenhum backup.
backup-list-entry = { $when }, { $size }
backup-restore-confirm = Restaurar { $name }? Os saves da sua cópia do ReCoF serão substituídos.
backup-restored = O backup foi restaurado.
backup-verify-failed = Não foi possível reler o backup depois de escrevê-lo, então ele não é confiável. Nada foi alterado.
backup-auto = Feito automaticamente antes de atualizar para { $version }

## Importar da cópia do Steam

import-title = Importar progresso
import-explain = Copia seus saves, configurações e desbloqueios da instalação do Steam para a cópia do ReCoF. Nada é escrito dentro da instalação do Steam, e nada é copiado no sentido contrário.
import-nothing-found = A cópia do Steam não tem saves para importar.
import-overwrite-title = Isto vai substituir arquivos que você já tem
import-overwrite-body = { $count } arquivos da cópia do ReCoF serão substituídos. Antes é feito um backup.
import-done = { $count } arquivos foram importados.

## Mover

move-title = Mover a instalação
move-to = Mover para
move-running = Movendo
move-done = A instalação agora está em { $path }.
move-same-volume = No mesmo disco isso é imediato.

## Desinstalar

uninstall-title = Desinstalar o ReCoF
uninstall-explain = Isto remove a cópia do ReCoF e as versões guardadas. Sua instalação do Steam não é tocada.
uninstall-export-first = Exportar meus saves antes
uninstall-keep-backups = Manter meus backups de saves
uninstall-confirm = Remover { $path }?
uninstall-done = O ReCoF foi removido.

## Atalhos

shortcut-desktop = Atalho na área de trabalho
shortcut-start-menu = Atalho no menu Iniciar
shortcut-steam = Adicionar o ReCoF ao Steam como jogo externo
shortcut-steam-help = É a única coisa que o inicializador escreve fora das próprias pastas. O Steam precisa estar fechado, e antes é guardada uma cópia do shortcuts.vdf.
shortcut-steam-needs-steam-closed = Feche o Steam primeiro. O Steam reescreve esse arquivo ao sair, o que desfaria a mudança.
shortcut-steam-added = O ReCoF foi adicionado ao Steam. Reinicie o Steam para vê-lo.
shortcut-created = Atalho criado.

## Relatar um problema

bug-title = Relatar um problema
bug-explain = Isto reúne as versões, o resultado da última verificação, os dados do seu sistema e as últimas linhas do registro. Revise tudo, tire o que preferir não compartilhar, e o inicializador abre no seu navegador um relato já preenchido.
bug-never-sends = Nada é enviado para lugar nenhum. O inicializador só abre o seu navegador.
bug-collecting = Reunindo os dados
bug-open-issue = Abrir o relato no meu navegador
bug-copied = Copiado para a área de transferência.

## Configurações

settings-title = Configurações
settings-language = Idioma
settings-check-updates = Procurar atualizações ao abrir o inicializador
settings-keep-versions = Versões guardadas para voltar atrás
settings-open-logs = Abrir a pasta de registros
settings-about = Sobre

## Recuperação depois de uma operação interrompida

recovery-rolled-back = Uma operação interrompida foi desfeita. A instalação está como estava antes de começar.
recovery-rolled-forward = Uma operação interrompida foi concluída. A instalação está na versão { $version }.

## Erros

err-io = Não foi possível ler ou escrever um arquivo: { $path }
err-not-supported = Isto não está disponível neste sistema.
err-registry = Não foi possível ler a chave de registro do Windows { $key }.
err-platform-api = { $api } falhou.
err-no-game-exe = { $path } não contém cof.exe, então não é uma pasta de Cry of Fear.
err-no-game-dir = { $path } não contém uma pasta cryoffear, então não é uma pasta de Cry of Fear.
err-journal = Não foi possível concluir uma operação de instalação. Nada fica pela metade: o inicializador vai concluí-la ou desfazê-la na próxima vez que abrir.
err-interrupted = A operação foi interrompida.

err-no-trusted-keys = Esta compilação do inicializador não tem chave de assinatura, então não consegue verificar nenhuma versão. Nada foi instalado.
err-bad-signature = A assinatura desta versão não confere. Nada foi instalado. Baixe de novo, e se continuar falhando, relate.
err-bad-manifest = Esta versão se descreve de um jeito que o inicializador não aceita. Nada foi instalado.
err-launcher-too-old = Esta versão precisa de um inicializador mais novo. Atualize o inicializador primeiro.
err-wrong-build = Esta versão foi feita para outra versão de Cry of Fear.
err-hash-mismatch = Um arquivo baixado não é o que deveria ser. Nada foi instalado.

err-network = Não foi possível acessar o GitHub. Verifique sua conexão e tente de novo.
err-github = O GitHub respondeu com um erro: { $detail }
err-rate-limited = O GitHub está limitando as requisições desta conexão. Tente de novo em alguns minutos.
err-no-release = Ainda não foi publicada nenhuma versão neste canal.
err-command-line-too-long = A linha de comando teria { $length } caracteres, e o jogo aceita no máximo { $limit }. Encurte os argumentos extras.
err-declined = A permissão de administrador não foi dada, então nada foi alterado.
err-path-too-broad = { $path } é amplo demais para ser excluído.

## Configurações, em abas

settings-tab-look = Aparência
settings-tab-language = Idioma
settings-tab-updates = Atualizações
settings-tab-behaviour = Comportamento
settings-tab-about = Sobre

## Aparência

look-title = Aparência
look-show-hero = Usar a imagem de fundo
look-hero-dim = O quanto o fundo é escurecido
look-hero-dim-help = O bastante para o texto por cima continuar legível.
look-grain = Granulado de filme
look-command-line = Mostrar a linha de comando na tela principal

look-artwork-title = Suas próprias imagens
look-artwork-help = O inicializador não traz nenhuma imagem do jogo. Coloque as suas nesta pasta e ele as usará: hero.png para o fundo, logo.png para o título, icon.png para o ícone da janela. Elas ficam nesta máquina e nunca entram em uma publicação.
look-open-theme = Abrir a pasta de imagens
look-reload-art = Recarregar as imagens
look-using-art = Usando suas imagens: { $pieces }
look-no-art = Nenhuma imagem encontrada, então o inicializador desenha as próprias.

## Comportamento

behaviour-minimize = Minimizar o inicializador quando o jogo começar
behaviour-close = Fechar o inicializador quando o jogo começar
behaviour-close-help = Tem prioridade sobre minimizar.

## Segurança do Windows

defender-title = Segurança do Windows
defender-why = O ReCoF e este inicializador ainda não são assinados, então antivírus podem bloquear ou apagar os arquivos deles por engano.
defender-offer = O inicializador pode adicionar estes itens às exclusões da Segurança do Windows, para que o Microsoft Defender não mexa neles:
defender-admin = O Windows vai pedir permissão de administrador.
defender-add = Adicionar exclusões
defender-not-now = Agora não
defender-never = Não perguntar de novo
defender-waiting = Aguardando o Windows...
defender-done = A Segurança do Windows não vai mais mexer no inicializador nem no ReCoF.
defender-failed = Não foi possível adicionar as exclusões. Os registros têm os detalhes.
defender-checking = Procurando as pastas...
defender-settings-help = Adiciona de novo as pastas do inicializador e do ReCoF às exclusões da Segurança do Windows, por exemplo se o Microsoft Defender bloqueou ou apagou um arquivo.
defender-settings-ask = Oferecer isto quando o inicializador abrir

## Sobre

about-what = O ReCoF Launcher instala, atualiza e inicia o ReCoF, a recompilação melhorada de Cry of Fear. Ele copia sua instalação do Steam para uma pasta que você escolher e nunca escreve dentro da do Steam.
about-made-by = Feito por { $author }, que também faz o ReCoF.
about-version = Inicializador { $version }
about-licence = Licença MIT. O código está em { $url }.
about-recof = O ReCoF está em { $url }.
about-font = O título está composto em Archivo Black, sob a SIL Open Font License 1.1.
about-not-affiliated = Sem ligação com a Team Psykskallar. Cry of Fear pertence aos seus autores; este inicializador apenas instala uma recompilação feita a partir da sua própria cópia.

## Créditos das imagens

look-credits-title = Créditos das imagens
look-credits-none = Estas imagens vieram sem créditos.
look-credits-help = As imagens não fazem parte do inicializador. Elas vêm da publicação do ReCoF e pertencem a quem as fez.
look-forget-art = Remover as imagens
nav-home = Início
nav-options = Opções de inicialização
nav-maintain = Manutenção
nav-bug = Relatar um problema
nav-settings = Configurações
nav-folder = Abrir a pasta da instalação
home-more = Mais
home-stat-last-played = Jogado pela última vez
home-stat-playtime = Tempo total de jogo
home-stat-version = Versão instalada
home-link-github = ReCoF no GitHub
home-link-website = Site do ReCoF
home-link-discord = Servidor do ReCoF no Discord
home-played-never = Nunca
home-played-today = Hoje
home-played-yesterday = Ontem
home-played-days = Há { $days } dias
home-playtime-none = Nada ainda
home-playtime-minutes = { $minutes } min
home-playtime-hours = { $hours } h { $minutes } min
updates-check-title = Verificar atualizações
updates-check-now = Verificar agora
nav-achievements = Conquistas
home-stat-achievements = Conquistas
achievements-title = Conquistas
achievements-account = Conta Steam
achievements-verified = Verificado
achievements-modified = Arquivo modificado
achievements-modified-help = Este arquivo foi alterado fora do jogo, então as conquistas dele não contam.
achievements-unverified = Não verificado
achievements-unverified-help = Esta compilação do inicializador não consegue conferir o arquivo, então mostra o que está nele.
achievements-none-yet = Nenhuma conquista ainda
achievements-no-list = Esta versão do ReCoF não tem conquistas.
achievements-filter-all = Todas
achievements-filter-unlocked = Desbloqueadas
achievements-filter-locked = Bloqueadas
achievements-filter-empty = Nada para mostrar aqui.
achievements-hidden = Conquista oculta
achievements-unlocked-on = Desbloqueada em { $date }
achievements-difficulty-1 = Fácil
achievements-difficulty-2 = Normal
achievements-difficulty-3 = Difícil
achievements-difficulty-4 = Pesadelo
achievements-coop = Cooperativo
achievements-coop-help = Conquistada em uma partida cooperativa

## The redesigned main screen and launch options
home-ready = Pronto para jogar
home-running = O ReCoF está em execução
launch-options-help = Como o jogo inicia: a tela, as opções do ReCoF e argumentos extras.
## Linux: Proton

options-section-proton = Proton
launch-proton = Versão do Proton
launch-proton-auto = Automática ({ $name })
launch-proton-recommended = recomendada
launch-proton-help = No Linux, o ReCoF roda pelo Proton, a camada de compatibilidade gratuita da Steam para jogos de Windows. A versão recomendada é o Proton 11.0. O launcher sempre faz o Proton carregar o opengl32.dll do próprio ReCoF, de que a lanterna e as luzes dinâmicas precisam.
launch-proton-refresh = Procurar de novo
launch-no-proton = Nenhuma versão do Proton está instalada. Instale o Proton 11.0 pela Steam (é gratuito) e tente de novo.
launch-no-runtime = Esta versão do Proton precisa de um Steam Linux Runtime que não está instalado. Instale-o pela Steam e tente de novo.
launch-install-with-steam = Instalar pela Steam
launch-proton-log = Gravar um log do Proton
launch-proton-log-help = O Proton grava steam-223710.log em { $path }. Útil para relatar um bug; fora isso, deixe desligado.
launch-discord-bridge = Status do Discord pelo Proton
launch-discord-bridge-help = Mostra o ReCoF no seu status do Discord. Só o GE-Proton e o Proton-CachyOS têm a ponte necessária.
launch-proton-env = Ambiente extra
launch-proton-env-help = Pares CHAVE=VALOR separados por espaços, adicionados ao ambiente do jogo. Para testes.

## The classic main screen
home-group-recof = ReCoF
home-channel = Canal de versões
home-updates = Atualizações
home-changes-title = O que mudou na { $version }
home-changes-none = As notas aparecem quando o launcher acessar o GitHub.

## Custom campaigns
nav-campaigns = Campanhas
campaigns-title = Campanhas personalizadas
campaigns-subtitle = Campanhas feitas por jogadores. Cada uma vai numa pasta própria em cryoffear/custom, então nunca se mistura com os arquivos do jogo.
campaigns-install = Instalar de um zip
campaigns-installing = Instalando a campanha...
campaigns-open-folder = Abrir a pasta de campanhas
campaigns-refresh = Atualizar
campaigns-reading = Lendo as campanhas...
campaigns-none = Ainda não há campanhas personalizadas. Instale uma pelo zip dela ou coloque a pasta dela em cryoffear/custom.
campaigns-loose = Em cryoffear/maps, do jeito antigo: os arquivos dela estão misturados com os do jogo, então ela é removida à mão
campaigns-game = Vem com o jogo
campaigns-no-manifest = Sem arquivo .custom: o jogo não a mostra
campaigns-first-map = Primeiro mapa: { $map }
campaigns-saves = Saves: { $count }
campaigns-by = { $title } por { $author }
campaigns-play = Jogar
campaigns-remove = Remover
campaigns-remove-question = Remover a campanha em custom/{ $name }? A pasta dela é apagada; os saves ficam na pasta SAVE.
campaigns-installed = { $name } está instalada ({ $count } arquivos). Ela está na lista Custom Campaign do jogo.
campaigns-removed = { $name } foi removida. Os saves dela ficam na pasta SAVE.
campaigns-skipped = Deixados de fora na última instalação ({ $count }, não são arquivos de campanha): { $files }
campaign-not-zip = { $name } não é um zip que o launcher consiga ler.
campaign-no-maps = { $name } não tem mapas: nenhum maps/*.custom ou maps/*.bsp.
campaign-exists = Já existe uma campanha em custom/{ $name }. Remova-a primeiro para instalar de novo.
campaign-bad-folder = { $name } não é uma pasta de campanha em cryoffear/custom.
