# Booking confirmation page (templates/confirmed.html)

confirmed-page-title-pending = Agendamento pendente
confirmed-page-title-booked = Agendamento confirmado

confirmed-heading-reschedule-requested = Reagendamento solicitado
confirmed-heading-rescheduled = Reagendado!
confirmed-heading-pending = Aguardando confirmação
confirmed-heading-booked = Está agendado!

confirmed-subtitle-reschedule-requested = Seu pedido de reagendamento foi enviado para { $host }. Você receberá um e-mail em { $email } assim que for aprovado.
confirmed-subtitle-rescheduled = Seu agendamento foi remarcado. Um e-mail de confirmação foi enviado para { $email }.
confirmed-subtitle-pending = Sua solicitação de agendamento foi enviada para { $host }. Você receberá um e-mail em { $email } assim que for confirmada.
confirmed-subtitle-booked = Um e-mail de confirmação foi enviado para { $email }.

confirmed-detail-event = Evento:
confirmed-detail-date = Data:
confirmed-detail-time = Hora:
confirmed-detail-with = Com:
confirmed-detail-location = Local:
confirmed-detail-notes = Notas:
confirmed-detail-additional-guests = Convidados adicionais:

confirmed-book-another = Agendar outro horário

confirmed-add-to-calendar = Adicionar à agenda

# Slot picker (templates/slots.html)

## ilia-ov-slots
slots-time-format-24 = 24 h
slots-time-format-12 = 12 h
slots-prev-month = Mês anterior
slots-next-month = Próximo mês
slots-prev-week = Semana anterior
slots-next-week = Próxima semana
book-remove-guest = Remover convidado
ilia-error-back-to-site = Voltar ao site

slots-location-video = Chamada de vídeo
slots-location-phone = Ligação
slots-location-google-meet = Google Meet

slots-tz-label = Seu fuso horário
slots-time-format-label = Formato de horário

## ilia-ov5-guest
tz-city-midway = Midway
tz-city-hawaii = Havaí
tz-city-alaska = Alasca
tz-city-los-angeles = Los Angeles
tz-city-denver = Denver
tz-city-chicago = Chicago
tz-city-new-york = Nova York
tz-city-sao-paulo = São Paulo
tz-city-cape-verde = Cabo Verde
tz-city-london = Londres
tz-city-paris = Paris, Bruxelas
tz-city-helsinki = Helsinque, Kyiv
tz-city-moscow = Moscou
tz-city-dubai = Dubai
tz-city-india = Índia
tz-city-bangkok = Bangkok
tz-city-shanghai = Xangai
tz-city-tokyo = Tóquio
tz-city-sydney = Sydney
tz-city-auckland = Auckland

tz-group-common = Fusos horários comuns
tz-region-africa = África
tz-region-america = Américas
tz-region-antarctica = Antártida
tz-region-arctic = Ártico
tz-region-asia = Ásia
tz-region-atlantic = Oceano Atlântico
tz-region-australia = Austrália
tz-region-europe = Europa
tz-region-indian = Oceano Índico
tz-region-pacific = Oceano Pacífico
slots-offset-note-day = Os horários de %1 estão em %2 (mudança de horário em %3).
slots-offset-note-range = Mudança de horário em %1: a partir daí, os horários estão em %2.

slots-view-month = Visualização mensal
slots-view-week = Visualização semanal
slots-view-column = Visualização em colunas

slots-weekday-mon = Seg
slots-weekday-tue = Ter
slots-weekday-wed = Qua
slots-weekday-thu = Qui
slots-weekday-fri = Sex
slots-weekday-sat = Sáb
slots-weekday-sun = Dom

slots-weekday-mon-short = S
slots-weekday-tue-short = T
slots-weekday-wed-short = Q
slots-weekday-thu-short = Q
slots-weekday-fri-short = S
slots-weekday-sat-short = S
slots-weekday-sun-short = D

slots-select-date = Selecione uma data

## ilia-ov3-guest
# The deferred slot load failed (slots.html); the booking form's TON price note (partials/ton_price.html).
slots-load-failed = Não foi possível carregar a disponibilidade. Atualize a página.
ton-book-price-note = pago em TON depois de agendar

slots-loading-availability = Carregando disponibilidade...
slots-click-highlighted = Selecione uma data destacada para ver horários disponíveis
slots-bookable-range-both = Agendável de { $from } até { $until }
slots-bookable-range-from = Agendável a partir de { $from }
slots-bookable-range-until = Agendável até { $until }
slots-no-longer-bookable = Este evento não está mais disponível para agendamento.
slots-no-times-month = Sem horários disponíveis nesse mês
slots-no-times-day = Sem horários disponíveis nesse dia
slots-no-availability-participants = Nenhuma disponibilidade encontrada para todos os participantes neste mês
slots-week-more = mais

# Booking form (templates/book.html)

book-page-title = Agendar { $title }
book-back-to-times = Voltar aos horários
book-name-label = Seu nome
book-name-placeholder = Maria Silva
book-email-label = E-mail
book-email-placeholder = maria@exemplo.com
book-email-invalid = Por favor, preencha um e-mail completo, incluindo o domínio (ex. maria@exemplo.com).
book-notes-label = Notas
book-notes-optional = (opcional)
book-notes-placeholder = Gostaria de conversar sobre algo em particular?
book-additional-guests-label = Convidados adicionais
book-additional-guests-hint = (opcional, até { $max })
book-add-guest-btn = + Adicionar e-mail de convidado
book-guest-email-placeholder = colega@exemplo.com
book-phone-label = Número de telefone
book-phone-placeholder = (11) 91234-5678
book-phone-help = Números locais funcionam; sem o + inicial, assumimos { $country }.
book-phone-optional-consequence = Deixe em branco se preferir não receber mensagens de texto sobre este agendamento.
book-phone-required = Este agendamento exige um número de telefone.
book-phone-invalid-title = Número de telefone inválido
book-phone-invalid = Por favor, informe um número para o qual possamos enviar SMS, ou deixe o campo em branco.
book-phone-country-search = Buscar
book-phone-country-label = Selecione o país
book-phone-country-none = Nenhum país selecionado
book-phone-country-no-results = Nenhum país corresponde a essa busca
captcha-label = Verificação de segurança
captcha-initial-state = Confirme que você é humano
captcha-verifying = Verificando...
captcha-solved = Você é humano
captcha-error = Erro
captcha-troubleshooting = Solução de problemas
captcha-wasm-disabled = Ative o WASM para resolver muito mais rapidamente
captcha-verify-aria = Clique para confirmar que você é humano
captcha-verifying-aria = Verificando, por favor espere
captcha-verified-aria = Verificado
captcha-required = Por favor, confirme que você é humano
captcha-error-aria = Ocorreu um erro, por favor tente novamente
book-confirm-button = Confirmar agendamento

# SMS notifications (src/sms/message.rs).
#
# These are text messages, billed per 160-character segment (70 if the text
# contains any character outside the GSM-7 alphabet, which includes most
# accented letters). Keep them short and plain.

sms-confirmed = Agendamento confirmado: { $event }, { $date } às { $time } ({ $tz }).
sms-cancelled = Agendamento cancelado: { $event }, { $date } às { $time } ({ $tz }).
sms-rescheduled = Agendamento remarcado: { $event } agora é { $date } às { $time } ({ $tz }).
sms-reminder = Lembrete: { $event } começa { $date } às { $time } ({ $tz }).

# Shared labels used across the cancel / decline / approve / reschedule / claim flows

common-detail-guest = Convidado:
common-detail-reason = Motivo:
common-reason-optional = (opcional)
common-close-page = Você pode fechar a página.

# Cancel flow (booking_cancel_form.html, booking_cancelled_guest.html)

cancel-page-title = Cancelar agendamento
cancel-heading = Cancelar agendamento
cancel-subtitle = Você está prestes a cancelar seu agendamento.
cancel-reason-label = Motivo
cancel-reason-placeholder-host = Explique ao anfitrião o motivo...
cancel-button = Cancelar agendamento
cancelled-heading = Agendamento cancelado
cancelled-subtitle = Seu agendamento foi cancelado e o anfitrião foi notificado.

# Decline flow (booking_decline_form.html, booking_declined.html)

decline-page-title = Recusar agendamento
decline-heading = Recusar agendamento
decline-subtitle = Você está prestes a recusar esta solicitação de agendamento.
decline-reason-placeholder-guest = Explique ao convidado o motivo...
decline-button = Recusar agendamento
declined-heading = Agendamento recusado
declined-subtitle = O agendamento foi recusado e o convidado foi notificado.

# Approve flow (booking_approve_form.html, booking_approved.html)

approve-page-title = Aprovar agendamento
approve-heading = Aprovar agendamento
approve-subtitle = Você está prestes a aprovar esta solicitação de agendamento.
approve-button = Aprovar agendamento
approved-heading = Agendamento aprovado
approved-subtitle = O agendamento foi confirmado e um e-mail de confirmação foi enviado para { $email }.

# Claim flow (booking_claim_form.html, booking_claimed.html, booking_already_claimed.html)

claim-page-title = Assumir agendamento
claim-heading = Assumir agendamento
claim-subtitle = Você está prestes a assumir este agendamento. Você será adicionado como participante.
claim-assigned-to = Atribuído a:
claim-button = Assumir este agendamento
claimed-page-title = Agendamento assumido
claimed-heading = Agendamento assumido
claimed-subtitle = Você assumiu este agendamento. Um convite de calendário foi enviado para o seu e-mail.
already-claimed-page-title = Já foi assumido
already-claimed-heading = Já foi assumido
already-claimed-subtitle = Este agendamento já foi assumido por { $name }.

# Generic error page (booking_action_error.html)

action-error-page-title = Erro na ação do agendamento

# Host-initiated reschedule (booking_host_reschedule.html)

host-resched-page-title = Reagendar agendamento — calrs
host-resched-heading = Reagendar agendamento
host-resched-subtitle = Isso enviará um e-mail para { $guest } pedindo que escolha um novo horário.
host-resched-currently = Atualmente:
host-resched-button = Enviar pedido de reagendamento
host-resched-cancel-link = Cancelar

# Guest reschedule confirmation (booking_reschedule_confirm.html)

resched-confirm-page-title = Confirmar reagendamento
resched-confirm-heading = Confirmar reagendamento
resched-confirm-subtitle = Você está prestes a mover seu agendamento para um novo horário.
resched-was = Antes:
resched-new = Novo:
resched-button = Confirmar reagendamento
resched-back-to-picker = Voltar à seleção de horários

# Base layout chrome (templates/base.html)

base-loader-checking = Verificando disponibilidade
base-loader-please-wait = Aguarde, carregando os dados mais recentes do calendário...
base-stop-impersonating = Encerrar personificação
base-theme-toggle = Alternar tema
base-language-choose = Escolha seu idioma
base-powered-by = Desenvolvido com

# Profile (templates/profile.html)

profile-pick-event-type-invite = Escolha um tipo de evento para agendar um horário.
profile-no-event-type = Ainda não há tipos de evento disponíveis.

# Month and weekday names + per-locale date format patterns.
# Used by server-side date formatters in src/i18n.rs.

common-month-1 = janeiro
common-month-2 = fevereiro
common-month-3 = março
common-month-4 = abril
common-month-5 = maio
common-month-6 = junho
common-month-7 = julho
common-month-8 = agosto
common-month-9 = setembro
common-month-10 = outubro
common-month-11 = novembro
common-month-12 = dezembro

common-weekday-long-mon = segunda-feira
common-weekday-long-tue = terça-feira
common-weekday-long-wed = quarta-feira
common-weekday-long-thu = quinta-feira
common-weekday-long-fri = sexta-feira
common-weekday-long-sat = sábado
common-weekday-long-sun = domingo

# Format patterns are parametric per locale to handle word order. Translators
# pick where each placeholder lands. Example outputs:
#   EN: April 2026  /  Tuesday, March 12, 2026
#   FR: avril 2026  /  mardi 12 mars 2026
#   ES: abril 2026  /  martes, 12 de marzo de 2026
common-format-month-year = { $month } de { $year }
common-format-long-date = { $weekday }, { $day } de { $month } de { $year }
common-format-date = { $day } de { $month } de { $year }

# Email signatures and shared bits (src/email.rs)

email-signature = — calrs
email-action-reschedule = Reagendar
email-action-cancel-booking = Cancelar agendamento

# Email: guest booking confirmation

# Kept to "event — date": Exchange titles the guest appointment after the
# email Subject header, not the ICS SUMMARY (#157).
email-confirm-subject = { $event } — { $date }
email-confirm-greeting = Olá { $name },
email-confirm-headline = Seu agendamento foi confirmado!
email-confirm-ics-attached-plain = Um convite de calendário está anexado.
email-confirm-ics-attached-html = Um convite de calendário está anexado a este e-mail.
email-confirm-need-to-cancel = Precisa cancelar? { $url }

# Email: guest reminder

email-reminder-subject = Lembrete: { $event } às { $time }
email-reminder-headline = Sua reunião está próxima.

# Email: guest cancellation

email-cancel-subject = Cancelado: { $event } — { $date }
email-cancel-headline-by-host = Seu agendamento foi cancelado por { $host }.
email-cancel-headline-by-guest = Seu agendamento foi cancelado.
email-cancel-ics-attached-plain = Um cancelamento de calendário está anexado.
email-cancel-ics-attached-html = Um cancelamento de calendário está anexado a este e-mail.

# Confirmation email: notice-window policy lines (src/email.rs)

email-confirm-cancel-notice = Observação: o cancelamento exige pelo menos { $minutes } minutos de antecedência.
email-confirm-reschedule-notice = Observação: o reagendamento exige pelo menos { $minutes } minutos de antecedência.

# Event type form: cancel/reschedule minimum notice (templates/event_type_form.html)

## ilia-ov-eventform
# The collapsed "Payment in TON" section's summary: no payment, or the price comes from the demand ladder.
ton-etf-hint-off = Grátis
ton-etf-hint-ladder = Pela demanda

# Google Meet (templates/event_type_form.html, src/google_meet.rs)
event-type-form-location-google-meet = Google Meet (link gerado automaticamente)
event-type-form-location-google-meet-hint = Na confirmação é criado um link exclusivo do Google Meet, em nome do anfitrião designado. Todo anfitrião (você ou cada membro elegível da equipe) precisa ter o Google Agenda conectado com uma agenda de gravação selecionada.
google-meet-prereq-no-host = O Google Meet exige um anfitrião com o Google Agenda conectado.
google-meet-prereq-no-eligible = O Google Meet exige pelo menos um membro elegível da equipe com o Google Agenda conectado.
google-meet-prereq-missing = O Google Meet exige que todo anfitrião tenha o Google Agenda conectado com uma agenda de gravação selecionada. Ainda faltam: { $names }. Conecte-os em Painel → Fontes de agenda.
google-meet-unavailable-title = O Google Meet não está disponível
google-meet-dynamic-group-unavailable = O anfitrião precisa do Google Agenda conectado com uma agenda de gravação selecionada.

event-type-form-cancel-notice-label = Antecedência mínima para cancelar
event-type-form-reschedule-notice-label = Antecedência mínima para reagendar
event-type-form-notice-help = Deixe em branco para não restringir.
event-type-form-resources-label = Recursos necessários
event-type-form-resources-hint = Os horários só são oferecidos quando os recursos selecionados estão disponíveis, conforme o modo abaixo.
event-type-form-resources-mode-all = Todos os recursos selecionados devem estar livres
event-type-form-resources-mode-round-robin = Basta um recurso livre (ele é atribuído ao agendamento)
event-type-form-notice-unit-minutes = minutos
event-type-form-notice-unit-hours = horas
event-type-form-notice-unit-days = dias
event-type-form-booking-horizon-label = Horizonte de agendamento
event-type-form-booking-horizon-help = Com quantos dias de antecedência os convidados podem agendar. Em branco para não limitar, 0 para apenas hoje.
event-type-form-bookable-range-label = Período agendável
event-type-form-bookable-from = de
event-type-form-bookable-until = até
event-type-form-bookable-range-help = Só é possível agendar nesses dias. Em branco para não limitar. Use as exceções para outros horários em dias específicos.
event-type-form-bookable-range-past-warning = Este período já terminou. O tipo de evento não é mais exibido publicamente.
event-type-form-bookable-range-too-far-warning = Este período começa daqui a mais de um ano. Os convidados podem agendar com no máximo um ano de antecedência, então os agendamentos abrem em { $date }.
event-type-form-bookable-range-horizon-warning = O horizonte de agendamento termina antes do início deste período. Os convidados podem agendar a partir de { $date }.
event-type-form-bookable-range-bookings-outside =
    { $count ->
        [one] 1 agendamento existente fica fora do período agendável.
       *[other] { $count } agendamentos existentes ficam fora do período agendável.
    }
event-type-form-bookable-range-bookings-link = Ver agendamentos
event-type-form-saved = Salvo.

# Booking confirmation: cancel/reschedule policy notices (templates/confirmed.html)

confirmed-cancel-notice-info = O cancelamento exige pelo menos { $minutes } minutos de antecedência em relação à reunião.
confirmed-reschedule-notice-info = O reagendamento exige pelo menos { $minutes } minutos de antecedência em relação à reunião.

# Booking action blocked page (templates/booking_action_blocked.html)

booking-blocked-title-cancel = Este agendamento não pode mais ser cancelado online
booking-blocked-title-reschedule = Este agendamento não pode mais ser reagendado online
booking-blocked-body = O anfitrião exige pelo menos { $minutes } minutos de antecedência. Se não puder comparecer, envie um e-mail diretamente para <a href="mailto:{ $host_email }">{ $host_email }</a>.

# Dashboard event types listing (templates/dashboard_event_types.html)

## ilia-ov-dates
# Booking times on the dashboard lists: the day ("Today", "Tomorrow", a weekday
# or a date), then the start and end times and the host timezone.
dashboard-when-today = Hoje
dashboard-when-tomorrow = Amanhã
dashboard-when-range = { $date }, { $start } — { $end } { $tz }

dashboard-event-types-copy = Copiar
dashboard-event-types-copied = Copiado!
dashboard-event-types-copy-title = Copiar link de agendamento
dashboard-event-types-copy-failed = Falha ao copiar

# Dashboard sidebar and shared chrome (templates/dashboard_base.html)

## ilia-ov-shell
nav-menu = Menu
event-types-more-actions = Mais ações

nav-section-scheduling = Agendamento
nav-overview = Visão geral
nav-event-types = Tipos de evento
nav-bookings = Agendamentos
nav-teams = Equipes
nav-section-shared-links = Links compartilhados
nav-invite-links = Links de convite
nav-section-calendars = Agendas
nav-sources = Fontes
nav-section-personal = Pessoal
nav-settings = Perfil e configurações
nav-troubleshoot = Diagnóstico
nav-section-admin = Administração
nav-admin-panel = Painel de administração
nav-sign-out = Sair
nav-release-notes = Ver as notas da versão

# Timezone mismatch banner (templates/dashboard_base.html)

tz-banner-text = O fuso horário do seu navegador é { $detected }, mas o seu fuso de agendamento está definido como { $current }.
tz-banner-update = Atualizar
tz-banner-dismiss = Dispensar

# Markdown editor toolbar (templates/dashboard_base.html)

editor-link-prompt = Informe a URL:
editor-link-default-label = texto do link
editor-placeholder-text = texto
editor-nothing-to-preview = Nada para pré-visualizar

# Dashboard overview (templates/dashboard_overview.html)

overview-page-title = Painel
overview-welcome = Olá, { $name }
overview-public-page = Página pública:
overview-avail-banner-title = Disponibilidade padrão
overview-avail-banner-body = Seu horário de trabalho padrão foi definido de segunda a sexta, das 9h às 17h. Ele é usado quando outras pessoas incluem você em reuniões de grupo dinâmicas.
overview-avail-banner-cta = Revise sua disponibilidade
overview-dismiss = Dispensar
overview-getting-started = Primeiros passos
overview-getting-started-help = Siga estes passos para começar a aceitar agendamentos.
overview-step-connect-calendar = Conectar uma agenda
overview-step-first-event-type = Criar seu primeiro tipo de evento
overview-step-share-link = Compartilhar seu link de agendamento
overview-pending-approval = Aguardando aprovação
overview-booking-with = { $title } com { $guest }
overview-badge-pending = pendente
overview-guest-booked = Agendado pelo convidado:
overview-confirm = Confirmar
overview-decline = Recusar
overview-stat-event-types = Tipos de evento
overview-stat-upcoming = Próximos agendamentos
overview-stat-pending = Aguardando aprovação
overview-stat-sources = Fontes de agenda
overview-quick-actions = Criar um tipo de evento
overview-action-public-title = Página de agendamento pública
overview-action-public-desc = Compartilhe um link: qualquer pessoa pode escolher um horário e agendar com você.
overview-action-team-title = Agendamento de equipe
overview-action-team-desc = Distribua os agendamentos entre os membros da equipe ou encontre um horário em que todos estejam livres.
overview-action-team-desc-empty = Crie primeiro uma equipe e depois configure tipos de evento compartilhados.
overview-action-private-title = Privado, apenas por convite
overview-action-private-desc = Gere links de uso único para contatos específicos. Mais ninguém consegue agendar.
overview-action-shared-title = Links de convite compartilhados
overview-action-shared-desc = Qualquer colega da equipe pode gerar links de agendamento para compartilhar externamente.
overview-action-reason-calendar = Conecte uma agenda primeiro
overview-action-reason-ask-admin = Peça a um administrador que crie uma equipe
overview-action-reason-team-admin = Requer uma equipe: crie uma primeiro
overview-action-reason-team-member = Requer uma equipe: peça a um administrador

# Dashboard bookings (templates/dashboard_bookings.html)

## ilia-ov-lists
team-form-slug-placeholder = engenharia
troubleshoot-label-past = Já passou
troubleshoot-legend-beyond-horizon = Além do horizonte ou do período

bookings-page-title = Agendamentos
bookings-pending-approval = Aguardando aprovação
bookings-available-to-claim = Disponíveis para assumir
bookings-upcoming = Próximos agendamentos
bookings-with = { $title } com { $guest }
bookings-guest-booked = Agendado pelo convidado:
bookings-resource = Recurso:
bookings-confirm = Confirmar
bookings-reschedule = Remarcar
bookings-decline = Recusar
bookings-claim = Assumir
bookings-badge-awaiting-reschedule = remarcação pendente
bookings-badge-writeback-failed = fora da sua agenda
bookings-writeback-failed-detail = Falha ao gravar na agenda: { $error }
bookings-cancel = Cancelar
bookings-reason-placeholder = Motivo (opcional)
bookings-confirm-cancel = Confirmar o cancelamento
bookings-back = Voltar
bookings-empty = Ainda não há agendamentos futuros.<br>Compartilhe seus { $link } para que outras pessoas possam agendar com você.
bookings-empty-link-label = links de tipos de evento

# Dashboard teams listing (templates/dashboard_teams.html)

teams-page-title = Equipes
teams-heading = Equipes
teams-new = Nova
teams-badge-public = pública
teams-badge-private = privada
teams-settings = Configurações
teams-view = Ver
teams-empty = Ainda não há equipes.
teams-empty-admin = { $link } para colaborar com sua equipe.
teams-empty-admin-link-label = Crie uma
teams-empty-member = As equipes são criadas pelos administradores. Peça a eles que criem uma e adicionem você como membro.

# Dashboard invite links (templates/dashboard_internal.html)

invite-links-page-title = Links de convite
invite-links-heading = Links de convite
invite-links-new = Novo evento interno
invite-links-help = Gere links de agendamento de uso único para tipos de evento internos. Qualquer colega autenticado pode criar e compartilhar links aqui.
invite-links-duration = { $minutes } min
invite-links-hosted-by = Organizado por { $host }
invite-links-get-link = Obter link
invite-links-invites = Convites
invite-links-empty = Ainda não há tipos de evento internos.<br>{ $link } com visibilidade «Interno» para que qualquer colega possa gerar links de agendamento.
invite-links-empty-link-label = Crie um tipo de evento
invite-links-js-generating = Gerando...
invite-links-js-copied = Copiado!
invite-links-js-error = Erro

teams-member-count =
    { $count ->
        [one] { $count } membro
       *[other] { $count } membros
    }

# Dashboard calendar sources (templates/dashboard_sources.html)

sources-page-title = Fontes de agenda
sources-heading = Fontes de agenda
sources-add = Adicionar
sources-last-sync = Última sincronização:
sources-sync-failing = Sincronização falhando desde { $since } UTC: { $error }
sources-sync = Sincronizar
sources-full-resync = Ressincronização completa
sources-full-resync-title = Limpar o cache e baixar novamente todos os eventos do servidor
sources-test = Testar
sources-reconnect = Reconectar
sources-reconnect-title = Refazer o fluxo de consentimento do Google
sources-edit = Editar
sources-remove = Remover
sources-remove-confirm = Remover a fonte «{ $name }»? Isso apagará todos os eventos sincronizados a partir dela.
sources-no-write-calendar = Nenhuma agenda de gravação selecionada. Os agendamentos confirmados ficam no calrs e não são enviados para esta agenda. Escolha uma abaixo para ativar a gravação.
sources-write-bookings-to = Gravar os agendamentos em:
sources-write-none = Nenhuma (não gravar)
sources-empty = Nenhuma fonte de agenda conectada. { $link } para verificar a disponibilidade.
sources-empty-link-label = Adicione uma
sources-calendars = Agendas
sources-calendars-synced = Agendas sincronizadas: { $synced } de { $total }
source-calendars-page-title = Agendas a sincronizar
source-calendars-heading = Agendas a sincronizar
source-calendars-back = Voltar às fontes de agenda
source-calendars-help = Escolha quais agendas de { $name } o calrs sincroniza. Agendas desmarcadas nunca são baixadas e não bloqueiam a sua disponibilidade.
source-calendars-select-all = Selecionar todas
source-calendars-select-none = Desmarcar todas
source-calendars-write-badge = Reservas gravadas aqui
source-calendars-write-hint = As reservas confirmadas são gravadas nesta agenda, sincronizada ou não.
source-calendars-save = Salvar
source-calendars-saved = Salvo. As agendas recém-marcadas serão baixadas na próxima sincronização; use Sincronizar na página de fontes para baixá-las agora.
source-calendars-empty = Nenhuma agenda encontrada nesta fonte ainda. Sincronize para descobri-las.

# Dashboard event types listing (templates/dashboard_event_types.html)

event-types-page-title = Tipos de evento
event-types-heading = Tipos de evento
event-types-new = Novo
event-types-badge-disabled = desativado
event-types-badge-internal = interno
event-types-badge-private = privado
event-types-badge-resources = recursos
event-types-badge-active = ativo
event-types-badge-expired = expirado
event-types-badge-range-from = a partir de { $date }
event-types-badge-range-until = até { $date }
event-types-send-invites = Enviar convites
event-types-duration = { $minutes } min
event-types-mode-collective = coletivo
event-types-mode-round-robin = rodízio
event-types-edit = Editar
event-types-disable = Desativar
event-types-enable = Ativar
event-types-embed = Incorporar
event-types-overrides = Exceções
event-types-team-settings = Configurações da equipe
event-types-invites = Convites
event-types-view-public = Ver a página pública
event-types-view-page = Ver a página
event-types-delete = Excluir
event-types-delete-confirm = Excluir o tipo de evento «{ $title }»? Esta ação não pode ser desfeita.
event-types-duplicate = Duplicar
event-types-duplicate-title = { $title } (cópia)
event-types-empty = Ainda não há tipos de evento. { $link } para começar a aceitar agendamentos.
event-types-empty-link-label = Crie um

# Markdown editor toolbar (templates/settings.html, templates/team_form.html)

editor-bold = Negrito (Ctrl+B)
editor-italic = Itálico (Ctrl+I)
editor-strikethrough = Tachado
editor-code = Código embutido
editor-link = Inserir link (Ctrl+K)
editor-toggle-preview = Mostrar ou ocultar a pré-visualização
editor-preview = Pré-visualização

# Profile and settings (templates/settings.html)

## ilia-ov-settings
settings-choose-file = Escolher arquivo
settings-no-file = Nenhum arquivo escolhido
admin-provider-local = Senha
admin-provider-oidc = SSO
admin-theme-vates-desc = Vermelho e azul espacial

settings-page-title = Configurações
settings-heading = Perfil e configurações
settings-public-page-label = Sua página de agendamento pública
settings-copy = Copiar
settings-copied = Copiado!
settings-open = Abrir
settings-avatar = Avatar
settings-upload = Enviar
settings-remove = Remover
settings-display-name = Nome de exibição
settings-display-name-placeholder = Seu nome
settings-username = Nome de usuário
settings-username-hint = (usado na sua URL de agendamento)
settings-username-pattern-title = Apenas letras minúsculas, números e hifens
settings-username-help = Sua página de agendamento pública:
settings-title = Cargo
settings-title-placeholder = ex.: Engenheira de software, Gerente de produto
settings-title-help = Aparece no seu perfil público e na barra lateral.
settings-bio = Biografia
settings-bio-placeholder = Conte um pouco sobre você...
settings-bio-help = Aparece na sua página de agendamento pública. Aceita **negrito**, *itálico*, ~~tachado~~, `código` e [links](url).
settings-booking-email = E-mail de agendamento
settings-booking-email-help = Este endereço aparecerá nas suas páginas de agendamento públicas e nas notificações por e-mail. Deixe em branco para usar o e-mail de acesso.
settings-booking-email-warning = Verifique se este endereço existe no seu provedor de e-mail. Caso contrário, as notificações não serão entregues.
settings-timezone = Fuso horário
settings-timezone-help = Suas regras de disponibilidade e horários de agendamento são calculados neste fuso horário.
settings-language = Idioma
settings-language-auto = Automático (idioma do navegador)
settings-language-help = Escolha um idioma para a interface, ou deixe em Automático para seguir a configuração do navegador.
settings-public-page-language = Idioma das páginas públicas de agendamento
settings-public-page-language-visitor = O idioma de cada visitante
settings-public-page-language-host = Sempre o meu idioma
settings-public-page-language-help = Idioma do seu perfil público, das suas páginas de agendamento e dos e-mails que seus convidados recebem. "Sempre o meu idioma" usa o idioma escolhido acima.
settings-error-public-page-language = Escolha um idioma válido para as páginas públicas de agendamento.
settings-dynamic-group = Permitir que outras pessoas me incluam em links de grupo dinâmicos
settings-dynamic-group-help = Quando ativado, outros usuários podem criar URLs de reunião coletiva improvisadas que incluem você (ex.: { $example }).
settings-lend-resource = Emprestar meu acesso à agenda para reservas de recursos
settings-lend-resource-help = Quando um agendamento precisar reservar um recurso compartilhado (laboratório de demonstração, sala de reunião) no qual sua conta de agenda pode gravar, permita que o calrs use suas credenciais salvas para essa gravação.
settings-default-availability = Disponibilidade padrão
settings-default-availability-help = Seu horário de trabalho padrão. Usado nos links de grupo dinâmicos quando outras pessoas incluem você em uma reunião.
settings-copy-to-all = Copiar para todos os dias
settings-copy-to-all-title = Copiar as faixas do primeiro dia ativado para todos os outros dias ativados
settings-add-window = Adicionar faixa de horário
settings-remove-window = Remover a faixa
settings-save = Salvar as configurações
settings-appearance = Aparência
settings-theme-system = Sistema
settings-theme-light = Claro
settings-theme-dark = Escuro

# Sign in (templates/auth/login.html)

## ilia-ov-auth
ilia-mfa-recovery-copy = Copiar os códigos
ilia-mfa-recovery-copied = Códigos copiados
ilia-mfa-recovery-copy-manual = Não foi possível copiar. Os códigos estão selecionados: copie-os manualmente.

login-page-title = Entrar
login-heading = Entrar
login-subtitle = Entre na sua conta do calrs
login-sso = Entrar com SSO
login-or = ou
login-email = E-mail
login-password = Senha
login-submit = Entrar com e-mail
login-no-account = Ainda não tem uma conta? { $link }
login-register-link = Cadastre-se

# Registration (templates/auth/register.html)

register-page-title = Cadastro
register-heading = Criar uma conta
register-subtitle = Cadastre uma nova conta do calrs
register-domains-limited = O cadastro está limitado a: { $domains }
register-name = Nome
register-name-placeholder = Seu nome
register-email = E-mail
register-password = Senha
register-password-hint = (mín. 12 caracteres)
register-submit = Criar uma conta
register-have-account = Já tem uma conta? { $link }
register-signin-link = Entre

# Authentication errors (src/auth.rs)

auth-error-rate-limited = Muitas tentativas de login. Por favor, tente novamente mais tarde.
auth-error-invalid-credentials = E-mail ou senha inválidos
auth-error-internal = Erro interno
auth-error-registration-disabled = O cadastro está desativado.
auth-error-name-length = O nome deve ter entre 1 e 255 caracteres
auth-error-email-length = O e-mail deve ter entre 1 e 255 caracteres
auth-error-email-invalid = Por favor, informe um endereço de e-mail válido
auth-error-email-domain = Domínio de e-mail não permitido
auth-error-password-length = A senha deve ter pelo menos 12 caracteres
auth-error-email-taken = Este e-mail já está cadastrado
auth-error-create-failed = Não foi possível criar a conta

# Calendar source test and write-back setup (templates/source_test.html, templates/source_write_setup.html)

source-test-page-title = Fonte de agenda
source-test-sync-heading = Sincronização: { $name }
source-test-heading = Teste de conexão
source-write-page-title = Configurar a gravação na agenda
source-write-back = Voltar ao painel
source-write-heading = Onde os agendamentos devem ser gravados?
source-write-help = Quando alguém agendar uma reunião com você, o calrs pode criar o evento automaticamente na sua agenda. Escolha em qual agenda gravar os agendamentos de { $name }.
source-write-save = Salvar
source-write-skip = Pular por enquanto
source-write-sync-results = Resultados da sincronização

source-write-event-count =
    { $count ->
        [one] { $count } evento
       *[other] { $count } eventos
    }

# Date overrides (templates/overrides.html)

overrides-page-title = Exceções por data
overrides-heading = Exceções por data
overrides-back-teams = Voltar às equipes
overrides-back-event-types = Voltar aos tipos de evento
overrides-intro = Adicione exceções para datas específicas em { $title }
overrides-add-heading = Adicionar uma exceção
overrides-date = Data
overrides-type = Tipo de exceção
overrides-type-blocked = Bloquear o dia inteiro
overrides-type-custom = Horário personalizado
overrides-start-time = Horário de início
overrides-end-time = Horário de término
overrides-add-submit = Adicionar a exceção
overrides-existing = Exceções existentes
overrides-badge-blocked = bloqueada
overrides-badge-custom = horário personalizado
overrides-delete = Excluir
overrides-delete-confirm = Excluir esta exceção?
overrides-empty = Ainda não há exceções por data.<br>Use o formulário acima para bloquear datas específicas (feriados, folgas) ou definir um horário personalizado.

# Public team page (templates/team_profile.html)

team-profile-subtitle = Escolha um tipo de evento para agendar um horário.
team-profile-empty = Ainda não há tipos de evento disponíveis.

# Availability troubleshoot (templates/troubleshoot.html, src/web/mod.rs)

## ilia-ov2-lists
# The troubleshoot timeline's legend entry for time already gone today.
troubleshoot-legend-past = Tempo passado
# Accessible names of the troubleshoot page's day arrows.
troubleshoot-prev-day = Dia anterior
troubleshoot-next-day = Dia seguinte
# Accessible name of a member's role select on the team settings page.
team-settings-role-of = Função de { $name }

troubleshoot-page-title = Diagnóstico
troubleshoot-empty = Nenhum tipo de evento encontrado. { $link } para começar a diagnosticar a disponibilidade.
troubleshoot-empty-link-label = Crie um
troubleshoot-subtitle = Veja por que os horários de { $title } estão disponíveis ou bloqueados
troubleshoot-duration = { $minutes } min
troubleshoot-buffer-before = { $minutes } min de intervalo antes
troubleshoot-buffer-after = { $minutes } min de intervalo depois
troubleshoot-min-notice = { $minutes } min de antecedência
troubleshoot-blocked-override = Bloqueado por uma exceção de data (folga)
troubleshoot-custom-hours-active = Exceção de horário personalizado ativa (substitui as regras semanais)
troubleshoot-legend-available = Disponível
troubleshoot-legend-calendar-event = Evento da agenda
troubleshoot-legend-booking = Agendamento
troubleshoot-legend-resource = Recurso ocupado
troubleshoot-legend-outside = Fora do horário
troubleshoot-legend-buffer = Intervalo / antecedência mínima
troubleshoot-blocked-slots = Horários bloqueados
troubleshoot-none-date-blocked = Esta data está bloqueada por uma exceção de disponibilidade (folga). Nenhum horário disponível.
troubleshoot-none-custom-hours = Há uma exceção de horário personalizado ativa, mas nenhuma faixa corresponde. Verifique as configurações da exceção.
troubleshoot-none-no-rules = Não há regras de disponibilidade para este dia da semana. Este tipo de evento não pode ser agendado em { $date }.
troubleshoot-none-all-bookable = Nenhum horário bloqueado dentro do período de disponibilidade. Todos os horários podem ser agendados.
troubleshoot-label-outside = Fora da disponibilidade
troubleshoot-label-available = Disponível
troubleshoot-label-min-notice = Antecedência mínima ({ $minutes } min)
troubleshoot-label-beyond-horizon = Além do horizonte de agendamento ({ $days } dias)
troubleshoot-label-outside-date-range = Fora do período agendável
troubleshoot-label-buffer = Intervalo ({ $minutes } min)
troubleshoot-label-resource-busy = Recurso ocupado: { $names }
troubleshoot-detail-around = Em torno de: { $label }
troubleshoot-detail-around-booking = Em torno do agendamento de { $guest }
troubleshoot-reason-calendar-event = Evento da agenda: { $label }
troubleshoot-reason-booking = Agendamento: { $label }

# Invite management (templates/invite_form.html)

invites-heading = Convites
invites-back-teams = Voltar às equipes
invites-back-event-types = Voltar aos tipos de evento
invites-intro = Envie links de convite para { $title }
invites-capped = <strong>A entrada foi limitada a { $max } destinatários por envio.</strong> Envie o restante em outra leva.
invites-failed-hint = — consulte os logs do servidor para mais detalhes.
invites-quick-link = Link rápido
invites-quick-link-help = Gere um link de uso único e copie-o para a área de transferência.
invites-get-link = Obter link
invites-or-email = Ou enviar por e-mail
invites-recipients = Destinatários
invites-recipients-hint = (um e-mail por linha, no máximo { $max })
invites-message = Mensagem pessoal
invites-message-hint = (opcional, enviada a todos os destinatários)
invites-message-placeholder = Estou ansioso para te mostrar uma demonstração...
invites-expires-in = Expira em
invites-expires-days = { $days } dias
invites-expires-never = Nunca
invites-allow-multiple = Permitir vários agendamentos por destinatário
invites-send = Enviar os convites
invites-sent-heading = Convites enviados
invites-badge-expired = expirado
invites-badge-used = usado
invites-badge-active = ativo
invites-sent-by = Enviado por { $name }
invites-uses = { $used }/{ $max } usos
invites-expires-at = Expira em { $date }
invites-copy-link = Copiar o link
invites-delete = Excluir
invites-delete-confirm = Excluir este convite?
invites-empty = Ainda não há convites enviados. Use o formulário acima para mandar a alguém um link de agendamento.
invites-js-generating = Gerando...
invites-js-copied = Copiado!
invites-js-error = Erro

invites-sent-count =
    { $count ->
        [one] { $count } convite enviado.
       *[other] { $count } convites enviados.
    }

invites-skipped-invalid =
    { $count ->
        [one] { $count } linha inválida ignorada:
       *[other] { $count } linhas inválidas ignoradas:
    }

invites-skipped-duplicate =
    { $count ->
        [one] { $count } linha duplicada ignorada:
       *[other] { $count } linhas duplicadas ignoradas:
    }

invites-failed =
    { $count ->
        [one] { $count } convite falhou (BD ou SMTP):
       *[other] { $count } convites falharam (BD ou SMTP):
    }

# Calendar source form (templates/source_form.html)

source-form-title-edit = Editar a fonte de agenda
source-form-title-add = Adicionar uma agenda
source-form-heading-edit = Editar a fonte de agenda
source-form-heading-add = Conectar uma agenda
source-form-subtitle-edit = Atualize a conexão. Deixe a senha em branco para manter a atual. Depois de alterar a URL ou o usuário, execute uma sincronização para atualizar a lista de agendas detectadas.
source-form-subtitle-add = Conecte um servidor CalDAV ou o Microsoft Exchange (EWS) para que o calrs possa verificar a disponibilidade quando alguém agendar.
source-form-backend = Backend

## ilia-ov3-dash
# The "Other / generic CalDAV" preset on the new-source form; it also becomes the default source name.
source-form-preset-other = Outro servidor CalDAV

source-form-preset = Predefinição
source-form-connect-google = Conectar com o Google
source-form-google-unavailable = O Google Agenda não está disponível. Fale com a administração.
source-form-name = Nome de exibição
source-form-name-placeholder = Minha agenda
source-form-url-caldav = URL do CalDAV
source-form-url-ews = URL do endpoint EWS
source-form-username = Usuário
source-form-password = Senha
source-form-password-keep = Deixe em branco para manter a atual
source-form-password-placeholder = Senha de aplicativo ou senha da conta
source-form-skip-test = Pular o teste de conexão
source-form-skip-test-help = Use isto se o teste travar (acontece em algumas instalações do BlueMind ou do Zimbra). Você pode testar a conexão depois.
source-form-save = Salvar as alterações
source-form-add = Adicionar a fonte de agenda
source-form-help-google-configured = Clique no botão abaixo para autorizar o calrs a acessar seu Google Agenda.
source-form-help-google-unconfigured = A integração com o Google Agenda ainda não foi configurada. Peça à administração que configure as credenciais OAuth2 do Google no painel de administração.

# Calendar source form: provider help (templates/source_form.html)

source-form-help-bluemind = <strong>BlueMind</strong> — Use o endpoint DAV do seu servidor BlueMind.<br> Normalmente: <code>https://mail.yourcompany.com/dav/</code><br> O usuário é o seu <strong>endereço de e-mail</strong> (ex.: <code>alice@yourcompany.com</code>), não apenas o nome de login.<br> Se o teste de conexão travar, marque «Pular o teste de conexão» e sincronize direto.
source-form-help-nextcloud = <strong>Nextcloud</strong> — Use a raiz WebDAV, não a URL de uma agenda específica.<br> Normalmente: <code>https://cloud.example.com/remote.php/dav</code>
source-form-help-fastmail = <strong>Fastmail</strong> — Use seu endereço completo no caminho da URL.<br> Exemplo: <code>https://caldav.fastmail.com/dav/calendars/user/you@fastmail.com/</code><br> Use uma senha de aplicativo (Settings &rarr; Privacy &amp; Security &rarr; Integrations).
source-form-help-icloud = <strong>iCloud</strong> — Use <code>https://caldav.icloud.com/</code><br> Você precisa de uma senha de aplicativo de <a href="https://appleid.apple.com" target="_blank" style="color: var(--accent);">appleid.apple.com</a> (Segurança &rarr; Senhas de aplicativo).
source-form-help-zimbra = <strong>Zimbra</strong> — Use o endpoint DAV do seu servidor Zimbra.<br> Normalmente: <code>https://mail.example.com/dav/</code>
source-form-help-sogo = <strong>SOGo</strong> — Use o endpoint DAV do SOGo.<br> Normalmente: <code>https://mail.example.com/SOGo/dav/</code>
source-form-help-radicale = <strong>Radicale</strong> — Use a URL raiz do servidor.<br> Normalmente: <code>https://cal.example.com/</code>
source-form-help-baikal = <strong>Baikal</strong>: Use o endpoint DAV do seu servidor Baikal.<br> Normalmente: <code>https://cal.example.com/dav.php/</code>
source-form-help-exchange = <strong>Microsoft Exchange (EWS)</strong>. Use o endpoint SOAP:<br> <code>https://mail.example.com/EWS/Exchange.asmx</code><br> O usuário é o endereço da caixa postal; a senha precisa aceitar HTTP Basic sobre TLS (ative numa caixa de serviço se o seu tenant desativou o Basic).<br> Escolha também <strong>Microsoft Exchange (EWS)</strong> no menu Backend acima.
source-form-help-google = <strong>Google Agenda</strong>: conexão via OAuth2. Não é preciso senha.<br>
source-form-help-other = Informe a <strong>URL raiz DAV</strong> do seu servidor CalDAV, não a de uma agenda específica nem um link público.<br> O calrs descobrirá suas agendas automaticamente via PROPFIND (RFC 4791).

# Markdown editor toolbar, short labels (templates/team_form.html, templates/team_settings.html)

editor-bold-short = Negrito
editor-italic-short = Itálico
editor-link-short = Inserir link

# Team creation (templates/team_form.html)

team-form-heading = Nova equipe
team-form-name = Nome da equipe
team-form-name-placeholder = Engenharia
team-form-slug = Identificador
team-form-slug-hint = (identificador compatível com URL)
team-form-slug-pattern-title = Apenas letras minúsculas, números e hifens
team-form-description = Descrição
team-form-optional = (opcional)
team-form-description-placeholder = Do que esta equipe cuida...
team-form-description-help = Aparece na página da equipe. Aceita **negrito**, *itálico* e [links](url).
team-form-visibility = Visibilidade
team-form-public = Pública
team-form-private = Privada
team-form-visibility-help = Equipes privadas recebem um token de convite para compartilhar. As públicas aparecem na página de perfil da equipe.
team-form-members = Membros
team-form-members-help = Você será adicionado automaticamente como administrador da equipe. Adicione usuários específicos ou vincule grupos OIDC.
team-form-search-placeholder = Buscar usuários ou grupos...
team-form-search-users = Usuários
team-form-search-groups = Grupos OIDC
team-form-you = (você)
team-form-submit = Criar a equipe

# Team settings (templates/team_settings.html)

team-settings-page-title = Configurações
team-settings-subtitle = Configurações da equipe: os administradores da equipe podem editá-las.
team-settings-public-url = URL pública
team-settings-public-url-help = Qualquer pessoa pode agendar por este link.
team-settings-invite-link = Link de convite
team-settings-invite-link-help = Compartilhe este link para dar acesso à página de agendamento desta equipe privada.
team-settings-avatar = Avatar da equipe
team-settings-profile = Perfil
team-settings-description-placeholder = Fale sobre esta equipe...
team-settings-description-help = Aparece na página de agendamento pública da equipe. Aceita **negrito**, *itálico* e [links](url).
team-settings-visibility-help = Equipes públicas aparecem na página de perfil da equipe. As privadas exigem um link de convite.
team-settings-members-help = Gerencie quem faz parte desta equipe. Adicione usuários específicos ou vincule grupos OIDC para sincronização automática.
team-settings-role-member = Membro
team-settings-role-admin = Administrador
team-settings-oidc-group = Grupo OIDC
team-settings-remove = Remover
team-settings-save = Salvar as alterações
team-settings-danger-zone = Zona de perigo
team-settings-danger-help = Excluir esta equipe permanentemente. Os tipos de evento serão desvinculados, não excluídos. Esta ação não pode ser desfeita.
team-settings-delete = Excluir esta equipe
team-settings-delete-confirm = Excluir a equipe «{ $name }»? Esta ação não pode ser desfeita.

# Event type form (templates/event_type_form.html)

etf-heading-edit = Editar o tipo de evento
etf-heading-new = Novo tipo de evento
etf-disabled-banner = Este tipo de evento está desativado, por isso ninguém pode reservá-lo ainda.
etf-team = Equipe
etf-team-hint = (opcional: deixe em branco para um tipo de evento pessoal)
etf-team-personal = Pessoal
etf-scheduling-mode = Modo de atribuição
etf-mode-round-robin = Rodízio: atribuir a um membro disponível
etf-mode-collective = Coletivo: todos os membros precisam estar disponíveis
etf-scheduling-mode-help = «Rodízio» atribui o agendamento a um membro disponível (primeiro o menos ocupado). «Coletivo» exige que todos os membros estejam livres ao mesmo tempo.
etf-title = Título
etf-title-placeholder = Conversa inicial de 30 min
etf-slug = Identificador
etf-slug-placeholder = gerado a partir do título
etf-description-placeholder = Uma conversa rápida de apresentação para falar sobre...
etf-description-help = Aparece na página de agendamento. Aceita **negrito**, *itálico* e [links](url).
etf-location = Local
etf-location-link = Videochamada (URL fixa)
etf-location-jitsi = Jitsi (sala gerada automaticamente)
etf-location-webhook = Webhook (provedor próprio)
etf-location-phone = Telefone
etf-location-in-person = Presencial
etf-location-custom = Personalizado
etf-location-details = Detalhes
etf-location-details-placeholder = https://meet.example.com/minha-sala
etf-pattern-placeholder = Deixe em branco para usar o padrão da organização
etf-duration = Duração (minutos)
etf-slot-interval = Intervalo entre horários (minutos)
etf-slot-interval-placeholder = Igual à duração
etf-slot-interval-help = De quanto em quanto tempo os horários começam. Deixe em branco para acompanhar a duração.
etf-required-members = Membros necessários
etf-required-members-help = Todos os membros marcados precisam estar livres para que um horário seja oferecido. Desmarque quem quiser excluir (a disponibilidade dessa pessoa será ignorada).
etf-member-priority = Prioridade dos membros
etf-member-priority-help = Membros com prioridade mais alta recebem os agendamentos primeiro, quando disponíveis. Com a mesma prioridade, o equilíbrio segue os agendamentos recentes.
etf-member-timezone-title = Fuso horário do membro. O horário de trabalho pessoal dele é interpretado neste fuso.
etf-priority-high = Alta
etf-priority-medium = Média
etf-priority-low = Baixa
etf-section-availability = Disponibilidade
etf-timezone-help = Os horários abaixo são interpretados neste fuso. Em tipos de evento de equipe, escolha o fuso de trabalho da equipe (não necessariamente o de quem criou).
etf-reset-default = Restaurar meus padrões
etf-reset-default-title = Substituir estes horários pela disponibilidade padrão do seu perfil
etf-availability-prefilled = Preenchido a partir da sua { $link }. Você pode alterá-lo aqui para este tipo de evento.
etf-availability-prefilled-link = disponibilidade padrão
etf-section-buffers = Intervalos e antecedência
etf-buffer-before = Intervalo antes (min)
etf-buffer-after = Intervalo depois (min)
etf-min-notice = Antecedência mínima
etf-min-notice-help = Com quanta antecedência é preciso agendar.
etf-section-limits = Limites de agendamento
etf-first-slot-only = Um horário por dia
etf-first-slot-only-help = Mostrar apenas o primeiro horário disponível de cada dia.

## ilia-ov4-dash
etf-freq-per-member = Por membro da equipe

etf-freq-limit = Limitar a frequência de agendamentos
etf-freq-limit-help = Limitar quantas vezes este evento pode ser agendado por período.
etf-add-limit = Adicionar um limite
etf-section-options = Opções de agendamento
etf-requires-confirmation = Exige confirmação
etf-requires-confirmation-help = Os agendamentos ficarão pendentes até você aprová-los pelo painel.
etf-sms = Notificações por SMS
etf-sms-off = Desativadas, sem pedir telefone
etf-sms-optional = Opcional, os convidados podem deixar um número
etf-sms-required = Obrigatório, os convidados precisam deixar um número
etf-sms-help = Envia um SMS ao convidado, além do e-mail, quando o agendamento é confirmado, remarcado, cancelado ou está prestes a começar. Quem deixar o campo em branco simplesmente não recebe SMS. Requer um gateway de SMS no { $link }.
etf-admin-panel-link = painel de administração
etf-additional-guests = Convidados adicionais
etf-guests-none = Os convidados não podem adicionar outras pessoas
etf-additional-guests-help = Permitir que quem agenda convide outros participantes, que receberão o convite da agenda.
etf-default-view = Visualização padrão da agenda
etf-view-month = Mês: grade de calendário com lista de horários
etf-view-week = Semana: colunas de 7 dias com os horários
etf-view-column = Coluna: dias em lista com os horários
etf-view-week-short = semanal
etf-view-column-short = de coluna
etf-default-view-help = A visualização que os convidados veem primeiro. Eles podem trocar quando quiserem.
etf-conflict-calendars = Agendas para conflitos
etf-conflict-calendars-help = Escolha quais agendas verificar em busca de conflitos. Se nenhuma for escolhida, todas são usadas.
etf-no-resources = Ainda não há recursos compartilhados configurados. Adicione um (laboratório de demonstração, sala de reunião) no { $link } para exigi-lo aqui.
etf-section-access = Acesso e notificações
etf-visibility-public = Público: visível no seu perfil
etf-visibility-internal = Interno: qualquer colega pode gerar links de convite
etf-visibility-private = Privado: apenas por link de convite
etf-visibility-help = Define quem pode ver e agendar este tipo de evento.
etf-vis-internal = Interno
etf-reminder = Lembrete do agendamento
etf-reminder-none = Sem lembrete
etf-reminder-help = Enviar um e-mail de lembrete para você e para o convidado antes da reunião.
etf-dynamic-group = Link de grupo dinâmico
etf-dynamic-group-help = Crie um link de reunião improvisado que verifica a disponibilidade sua e de outros usuários.
etf-dynamic-group-search = Busque um usuário para adicionar...
etf-dynamic-group-note = Só aparecem os usuários que permitem links de grupo dinâmicos.
etf-dynamic-group-url = URL do link de grupo
etf-watcher-teams = Equipes observadoras
etf-watcher-teams-help = As equipes selecionadas serão avisadas a cada agendamento. Seus membros podem assumir um agendamento para participar dele.
etf-save = Salvar as alterações
etf-create = Criar o tipo de evento
etf-js-loading = Carregando...
etf-js-no-default = Nenhum padrão definido
etf-js-reset-done = Restaurado!
etf-js-error = Erro
etf-js-remove-limit = Remover o limite
etf-period-day = Por dia
etf-period-week = Por semana
etf-period-month = Por mês
etf-period-year = Por ano

# Event type form: runtime summary hints (templates/event_type_form.html)

# %1 and %2 are substituted client-side; the values are only known once a field is edited.

etf-hint-no-days = Nenhum dia definido
etf-hint-every-day = Todos os dias
etf-fmt-day-one = %1 dia
etf-fmt-day-other = %1 dias
etf-fmt-hours = %1 h
etf-fmt-minutes = %1 min
etf-hint-buffer-both = %1 min antes, %2 min depois
etf-hint-buffer-before = %1 min de intervalo antes
etf-hint-buffer-after = %1 min de intervalo depois
etf-hint-notice = %1 de antecedência
etf-hint-no-buffers = Sem intervalos, pode agendar a qualquer hora
etf-hint-max = Máx. %1
etf-hint-period-day = /dia
etf-hint-period-week = /semana
etf-hint-period-month = /mês
etf-hint-period-year = /ano
etf-hint-no-limits = Sem limites
etf-hint-confirmation-required = Exige confirmação
etf-hint-auto-confirmed = Confirmação automática
etf-hint-extra-guests-one = até %1 convidado a mais
etf-hint-extra-guests-other = até %1 convidados a mais
etf-hint-view = visualização %1
etf-hint-reminder = lembrete %1 antes
etf-hint-no-reminder = sem lembrete

etf-guests-up-to =
    { $count ->
        [one] Até { $count } convidado adicional
       *[other] Até { $count } convidados adicionais
    }

etf-reminder-hours =
    { $count ->
        [one] { $count } hora antes
       *[other] { $count } horas antes
    }

etf-reminder-days =
    { $count ->
        [one] { $count } dia antes
       *[other] { $count } dias antes
    }

# Event type form: preset banners and meeting-pattern help (templates/event_type_form.html)
# Literal braces are escaped as {"{"} because Fluent reads a bare { as a placeable.

etf-preset-public = Você está criando um tipo de evento <strong>público</strong> &mdash; qualquer pessoa com o link pode agendar.
etf-preset-private = Você está criando um tipo de evento <strong>privado</strong> &mdash; só quem você convidar pode agendar.
etf-preset-internal = Você está criando um tipo de evento <strong>interno</strong> &mdash; qualquer colega pode compartilhar o link de agendamento.
etf-preset-team = Você está criando um tipo de evento <strong>de equipe</strong> &mdash; os agendamentos são distribuídos entre os membros da equipe.
etf-pattern-hint = Padrão próprio opcional. Marcadores: <code>{"{"}username{"}"}</code>, <code>{"{"}event{"}"}</code>, <code>{"{"}date{"}"}</code>, <code>{"{"}random{"}"}</code>. Deixe em branco para usar o padrão da organização definido pela administração.
etf-pattern-random-warning = Este padrão não tem o marcador <code>{"{"}random{"}"}</code>. Dois agendamentos deste tipo de evento no mesmo dia vão compartilhar a mesma sala, e o segundo convidado pode entrar na reunião do primeiro. Use salas fixas só se for exatamente isso que você quer.
etf-webhook-hint = A URL de reunião de cada agendamento vem do webhook que a administração configurou em Administração &rarr; Webhook de reunião. Aqui não é preciso nenhuma URL.

# Admin panel (templates/admin.html)

admin-page-title = Administração
admin-heading = Painel de administração
admin-action-refused = Ação recusada:
admin-error-last-admin = Este é o último administrador ativo. Promova ou reative outro administrador primeiro.
admin-logo = Logotipo da empresa
admin-logo-help = Aparece nas páginas de agendamento públicas. PNG, JPEG, GIF ou WebP, no máximo 2 MB.
admin-logo-refused = O logotipo não foi salvo. Envie uma imagem PNG, JPEG, GIF ou WebP de no máximo 2 MB.
admin-favicon = Favicon
admin-favicon-help = Aparece nas abas do navegador e nos favoritos. Recomendado: um PNG quadrado de pelo menos 32×32 pixels, no máximo 512 KB. Sem um, aparece o caranguejo do calrs.
admin-favicon-refused = O favicon não foi salvo. Envie uma imagem PNG, JPEG, GIF ou WebP de no máximo 512 KB.
admin-upload-save-failed = Não foi possível gravar o arquivo no diretório de dados do servidor. O log do servidor tem os detalhes.

# User and team avatar uploads (#307)
avatar-upload-refused = A imagem não foi salva. Envie uma imagem PNG, JPEG, GIF ou WebP de no máximo 2 MB.
avatar-upload-save-failed = Não foi possível salvar a imagem no servidor. Tente novamente mais tarde ou peça ao seu administrador para verificar o log do servidor.
admin-company-link = Link da empresa
admin-company-link-help = Nas páginas de agendamento públicas, o logotipo aponta para esta URL. Deixe em branco para não criar link.
admin-theme = Tema
admin-theme-help = Escolha um tema de cores para todas as páginas. A alternância entre claro e escuro é independente: os temas se adaptam aos dois modos.
admin-theme-default = Padrão
admin-theme-default-desc = Azul limpo
admin-theme-nord-desc = Geada ártica
admin-theme-dracula-desc = Roxo escuro
admin-theme-gruvbox-desc = Retrô quente
admin-theme-solarized-desc = O clássico do Ethan
admin-theme-tokyo-desc = Cidade em neon
admin-theme-custom = Personalizado
admin-theme-custom-desc = Suas cores
admin-custom-colors = Cores personalizadas
admin-color-accent = Cor de destaque
admin-color-accent-hover = Destaque ao passar o cursor
admin-color-bg = Fundo
admin-color-surface = Superfície
admin-color-text = Texto
admin-save-theme = Salvar o tema
admin-users = Usuários ({ $count })
admin-user-filter = Filtrar por nome ou e-mail…
admin-badge-admin = administrador
admin-badge-disabled = desativado
admin-impersonate = Personificar
admin-demote = Rebaixar
admin-promote = Promover
admin-disable = Desativar
admin-enable = Ativar
admin-delete = Excluir
admin-no-users-match = Nenhum usuário corresponde ao filtro.
admin-no-users = Ainda não há usuários.
admin-groups = Grupos ({ $count })
admin-group-filter = Filtrar por nome do grupo…
admin-group-name = Nome do grupo
admin-weight = peso:
admin-no-groups-match = Nenhum grupo corresponde ao filtro.
admin-no-groups = Ainda não há grupos sincronizados. Os grupos são sincronizados automaticamente a partir do seu provedor OIDC.
admin-auth-settings = Configurações de acesso
admin-registration-enabled = Cadastro ativado
admin-allowed-domains = Domínios de e-mail permitidos
admin-allowed-domains-hint = (separados por vírgulas, em branco para permitir todos)
admin-save-auth = Salvar as configurações de acesso
admin-system-settings = Configurações do sistema
admin-base-url = URL base
admin-base-url-help = URL pública desta instância. Usada nos redirecionamentos OIDC e nos links dos e-mails (aprovar/recusar, cancelar, lembretes).
admin-private-hosts = Lista de hosts privados permitidos
admin-private-hosts-help = Nomes de host, separados por vírgulas, que podem resolver para IPs privados ou reservados nas fontes CalDAV/EWS (exceção à proteção contra SSRF). Adicione apenas hosts que você controla (por exemplo, um servidor de agenda na mesma rede Docker). Deixe em branco para manter a proteção ativa em todos os hosts.
admin-german-formal = Tratamento em alemão
admin-german-formal-du = Informal (du)
admin-german-formal-sie = Formal (Sie)
admin-german-formal-help = Como as páginas e os e-mails se dirigem aos visitantes cujo navegador pede alemão. Quem escolheu um idioma em Perfil e configurações mantém o seu.
admin-unset-env = Remova a variável de ambiente para poder editar isto aqui.
admin-save-system = Salvar as configurações do sistema
admin-status = Status:
admin-status-enabled = ativado
admin-status-disabled = desativado
admin-status-disabled-paren = (desativado)
admin-status-configured = configurado
admin-status-not-configured = não configurado
admin-via-environment = (pelo ambiente)
admin-issuer = Emissor:
admin-client-id = ID do cliente:
admin-instance = Instância:
admin-oidc-settings = Configurações de OIDC
admin-oidc-enabled = OIDC ativado
admin-issuer-url = URL do emissor
admin-client-id-label = ID do cliente
admin-client-secret = Segredo do cliente
admin-keep-current-hint = (deixe em branco para manter o atual)
admin-keep-current-set-hint = (deixe em branco para manter o atual: já há um definido)
admin-keep-unchanged = Deixe em branco para não alterar
admin-oidc-auto-register = Cadastrar automaticamente os novos usuários vindos do OIDC
admin-save-oidc = Salvar as configurações de OIDC
admin-google = Google Agenda (OAuth2)
admin-save-google = Salvar as configurações OAuth2 do Google
admin-captcha = Captcha
admin-instance-url = URL da instância
admin-site-key = Chave do site
admin-secret = Segredo
admin-widget-url = URL do script do widget
admin-widget-url-help = Altere se o CDN estiver bloqueado. As mudanças valem logo após salvar.
admin-wasm-url = URL do WASM do widget
admin-wasm-url-help = De onde o widget carrega o seu solucionador. Indique o arquivo WASM servido pelo seu servidor Cap para que as páginas de reserva não acessem mais cdn.jsdelivr.net. Deixe vazio para o valor padrão.
admin-captcha-wasm-url-invalid = A URL do WASM do widget deve ser uma URL http(s) absoluta.
admin-captcha-disable-help = Deixe em branco a URL da instância, a chave do site e o segredo para desativar o captcha nas páginas de agendamento.
admin-save-captcha = Salvar as configurações do captcha
admin-resources = Recursos
admin-resources-help = Recursos compartilhados agendáveis (laboratório de demonstração, salas de reunião) baseados num feed de agenda. Vinculados a tipos de evento, um recurso ocupado bloqueia os agendamentos.
admin-resource-stats = Eventos em cache: { $events } &middot; Vinculado a { $attached } tipo(s) de evento
admin-never = nunca
admin-resource-sync-failed = (a última tentativa falhou: { $error })
admin-writeback-enabled = Gravação: ativada ({ $via })
admin-writeback-readonly = Gravação: somente leitura
admin-teams-allowed = Equipes permitidas:
admin-teams-allowed-none = nenhuma (apenas administradores globais)
admin-sync-now = Sincronizar agora
admin-test-write = Testar a gravação
admin-delete-resource-confirm = Excluir este recurso? Os tipos de evento que o usam deixarão de verificá-lo.
admin-name = Nome
admin-name-help = Deixe em branco para pegar o nome do feed.
admin-feed-url = URL do feed ICS (endereço de publicação)
admin-feed-url-help = BlueMind: o endereço de agenda público ou privado da agenda do recurso.
admin-caldav-url = URL da coleção CalDAV (para gravação)
admin-caldav-url-help = Opcional. No BlueMind é deduzida automaticamente da URL do feed.
admin-caldav-username = Usuário do CalDAV
admin-caldav-password = Senha do CalDAV
admin-resource-teams = Equipes autorizadas a usar este recurso
admin-resource-teams-help = Os administradores dessas equipes podem vincular o recurso aos tipos de evento da equipe. Em branco: apenas administradores globais.
admin-no-teams = Ainda não há equipes.
admin-save-resource = Salvar o recurso
admin-add-resource = Adicionar um recurso
admin-jitsi = Jitsi (links de reunião gerados automaticamente)
admin-jitsi-help = Quando o local de um tipo de evento é «Jitsi (sala gerada automaticamente)», o calrs monta uma URL de sala nova para cada agendamento acrescentando o padrão abaixo à sua URL base do Jitsi. Nenhuma chamada a API externa é necessária.
admin-display-name = Nome de exibição
admin-jitsi-display-name-placeholder = ex.: Meet DYB
admin-jitsi-display-name-help = Aparece para os convidados no seletor de horários e no formulário de agendamento. Se ficar em branco, usa-se «Videochamada».
admin-room-pattern = Padrão do nome da sala
admin-jitsi-disable-help = Deixe a URL base em branco para desativar a geração automática do Jitsi.
admin-save-jitsi = Salvar as configurações do Jitsi
admin-meeting-webhook = Webhook de reunião (provedor próprio)
admin-webhook-url = URL do webhook
admin-webhook-display-name-placeholder = ex.: Zoom, Whereby, Custom Meet
admin-webhook-display-name-help = Aparece para os convidados no lugar do rótulo genérico «Videochamada».
admin-authentication = Autenticação
admin-auth-none = Nenhuma
admin-auth-hmac = HMAC-SHA256 (cabeçalho X-Calrs-Signature)
admin-shared-secret = Segredo compartilhado
admin-webhook-disable-help = Deixe a URL em branco para desativar o webhook de reunião.
admin-save-webhook = Salvar as configurações do webhook
admin-smtp = Configurações de SMTP
admin-smtp-test-sent = E-mail de teste enviado.
admin-smtp-test-failed = Não foi possível enviar o e-mail de teste. Verifique os logs do servidor e suas configurações de SMTP.
admin-smtp-env-error = Erro na configuração de SMTP vinda do ambiente:
admin-smtp-host = Host:
admin-smtp-from = Remetente:
admin-smtp-enabled = SMTP ativado
admin-host = Host
admin-port = Porta
admin-tls-mode = Modo TLS
admin-tls-starttls = STARTTLS (porta 587)
admin-tls-implicit = TLS implícito (porta 465)
admin-tls-none = Nenhum, sem criptografia (apenas MTA local)
admin-smtp-username-hint = (deixe em branco para um relay sem autenticação)
admin-from-email = E-mail do remetente
admin-from-name = Nome do remetente
admin-save-smtp = Salvar as configurações de SMTP
admin-send-test-email = Enviar um e-mail de teste para
admin-send-test-email-hint = (por padrão, o e-mail da sua conta)
admin-send-test-email-btn = Enviar o e-mail de teste
admin-smtp-clear-confirm = Excluir a configuração de SMTP salva no banco de dados?
admin-clear-db-config = Limpar a configuração do banco de dados
admin-sms = Configurações de SMS
admin-sms-help = Opcional. Os SMS só são enviados em agendamentos de tipos de evento com as «Notificações por SMS» ativadas, e apenas quando o convidado deixou um número de telefone.
admin-sms-test-sent = Mensagem de teste enviada.
admin-sms-test-checked = Credenciais aceitas.
admin-sms-test-error = O gateway de SMS recusou a requisição.
admin-sms-captcha-warning = O formulário de agendamento é público e o número do destinatário vem do convidado, então SMS sem captcha é um relay aberto que outra pessoa pode cobrar de você. Configure o captcha acima e restrinja os países de destino nas configurações do seu gateway.
admin-sms-sent-today = Enviados hoje:
admin-sms-of-cap = de { $cap }
admin-sms-config-error = Erro na configuração de SMS:
admin-sms-gateway = Gateway:
admin-sms-account = Conta:
admin-sms-sender = Remetente:
admin-sms-enabled = SMS ativados
## ilia-ov3-admin
admin-sms-provider-webhook = Webhook próprio
admin-sms-webhook-secret = Segredo HMAC
admin-sms-gateway-label = Gateway
admin-required-on-switch = Obrigatório ao trocar de gateway
## ilia-ov2-settings
admin-sms-sender-label = Remetente
admin-sms-api-base-url = URL base da API
admin-sms-region-base-url = URL base da região
admin-sms-webhook-url = URL do webhook
admin-sms-twilio-sender-hint = Um número Twilio no formato E.164 (+15551234567), ou um ID de remetente alfanumérico onde o país de destino permitir.
admin-sms-twilio-base-url-hint = Opcional. Padrão: https://api.twilio.com. Use https: a credencial trafega por esta conexão.
admin-sms-gatewayapi-sender-hint = Até 11 caracteres alfanuméricos, ou 15 dígitos.
admin-sms-gatewayapi-base-url-hint = Opcional. Padrão: https://gatewayapi.com; use https://gatewayapi.eu para manter o tráfego na UE.
admin-sms-sevenio-sender-hint = Até 11 caracteres alfanuméricos, ou 16 dígitos.
admin-sms-sevenio-base-url-hint = Opcional. Padrão: https://gateway.seven.io.
admin-sms-webhook-sender-hint = Opcional. Repassado ao seu endpoint como "sender".
admin-sms-webhook-base-url-hint = O calrs envia aqui um POST {"{"}"to", "text", "sender"{"}"} e espera uma resposta 2xx.

admin-sms-docs = Documentação da API do { $provider }
admin-sms-country = Código de país padrão
admin-sms-country-hint = (usado quando os convidados informam um número local)
admin-sms-daily-cap = Limite diário
admin-sms-daily-cap-hint = (mensagens por dia para toda a instância, 0 para não limitar)
admin-sms-daily-cap-help = Passado o limite, o calrs para de enviar SMS e continua enviando e-mails, para que nenhum agendamento falhe porque o orçamento de SMS acabou.
admin-save-sms = Salvar as configurações de SMS
admin-send-test-sms = Enviar uma mensagem de teste para
admin-send-test-sms-hint-check = (deixe em branco para apenas verificar as credenciais)
admin-send-test-sms-hint-e164 = (formato E.164)
admin-test-gateway = Testar o gateway
admin-sms-clear-confirm = Excluir a configuração de SMS salva no banco de dados?
admin-sms-allow-all = Permitir que qualquer usuário ative os SMS nos seus tipos de evento
admin-sms-allow-all-help = Desativado por padrão: os SMS gastam crédito da conta configurada aqui, então apenas administradores podem colocar um tipo de evento em modo SMS.
admin-save-policy = Salvar a política
admin-page-of = Página %1 de %2
admin-show-more-js = Mostrar mais %1
admin-show-fewer = Mostrar menos

# Admin panel: strings carrying markup or literal braces (templates/admin.html)

admin-delete-user-confirm = Excluir permanentemente o usuário { $email }?{"\u000A"}{"\u000A"}Isso remove a conta dele, o perfil de agendamento, as fontes de agenda, os tipos de evento e todos os dados que pertencem exclusivamente a ele. Agendamentos passados serão excluídos junto com os tipos de evento.{"\u000A"}{"\u000A"}Para usuários de OIDC/SSO: se o cadastro automático estiver ativado, esta pessoa será recriada no próximo login.{"\u000A"}{"\u000A"}Esta ação não pode ser desfeita.
admin-system-settings-help = URL pública e configurações de segurança de rede. Também podem ser definidas pelas variáveis de ambiente <code>CALRS_BASE_URL</code> e <code>CALRS_ALLOW_PRIVATE_HOSTS</code>. Quando uma variável de ambiente está definida, ela <strong>tem prioridade</strong> sobre o valor abaixo.
admin-set-by-env = — definido pelo ambiente ({ $var }), tem prioridade sobre o valor salvo
admin-google-help = Para ativar a integração com o Google Agenda, crie credenciais OAuth2 no <a href="https://console.cloud.google.com/apis/credentials" target="_blank" style="color: var(--accent);">Google Cloud Console</a>. Ative a <strong>CalDAV API</strong> (leitura dos horários ocupados e gravação das reservas) e a <strong>Google Calendar API</strong> (links do Google Meet) e depois adicione { $redirect_uri } como URI de redirecionamento autorizado.
admin-room-pattern-help = Marcadores disponíveis: <code>{"{"}username{"}"}</code> (organizador), <code>{"{"}event{"}"}</code> (identificador do tipo de evento), <code>{"{"}date{"}"}</code> (AAAAMMDD), <code>{"{"}random{"}"}</code> (8 caracteres). Padrão: { $default }.
admin-room-pattern-warning = Sem <code>{"{"}random{"}"}</code> o nome da sala é previsível: dois convidados que agendem o mesmo tipo de evento no mesmo dia acabam na mesma sala e podem ver a reunião um do outro. Salas fixas são permitidas (por exemplo, uma sala pessoal por organizador), mas ative isso só se entender a contrapartida.
admin-meeting-webhook-help = Quando o local de um tipo de evento é «Webhook (provedor próprio)», o calrs envia os dados do agendamento por POST para esta URL na confirmação e espera de volta um corpo JSON <code>{"{"}"url": "https://..."{"}"}</code>.
admin-auth-hmac-help = Com HMAC, o calrs envia <code>X-Calrs-Signature: sha256=&lt;hex&gt;</code> calculado sobre o corpo bruto da requisição.
admin-tls-none-warning = Escolha <strong>Nenhum</strong> apenas para um relay nesta máquina que não ofereça STARTTLS, ou cujo certificado seja autoassinado. As mensagens, e quaisquer credenciais, trafegam sem criptografia.
admin-smtp-env-error-help = Corrija as variáveis de ambiente <code>CALRS_SMTP_*</code>, ou remova-as para gerenciar o SMTP pelo banco de dados aqui.
admin-smtp-env-managed = Gerenciado por <strong>variáveis de ambiente</strong> (têm prioridade sobre o banco de dados). Altere as variáveis <code>CALRS_SMTP_*</code>, ou remova-as para gerenciar o SMTP daqui.
admin-smtp-env-help = Como alternativa, configure por variáveis de ambiente (que têm prioridade sobre isto): <code>CALRS_SMTP_HOST</code>, <code>CALRS_SMTP_PORT</code>, <code>CALRS_SMTP_TLS_MODE</code> (<code>starttls</code>, <code>tls</code> ou <code>none</code>), <code>CALRS_SMTP_USERNAME</code>, <code>CALRS_SMTP_PASSWORD</code>, <code>CALRS_SMTP_FROM_EMAIL</code>, <code>CALRS_SMTP_FROM_NAME</code>. Só <code>CALRS_SMTP_HOST</code> e <code>CALRS_SMTP_FROM_EMAIL</code> são obrigatórias; omita usuário e senha para retransmitir por um MTA local sem autenticação.
admin-sms-env-error-help = Corrija as variáveis de ambiente <code>CALRS_SMS_*</code>, ou remova-as para gerenciar os SMS pelo banco de dados aqui.
admin-sms-env-managed = Gerenciado por <strong>variáveis de ambiente</strong> (têm prioridade sobre o banco de dados). Altere as variáveis <code>CALRS_SMS_*</code>, ou remova-as para gerenciar os SMS daqui.
admin-sms-env-help = Como alternativa, configure por variáveis de ambiente (que têm prioridade sobre isto): <code>CALRS_SMS_PROVIDER</code>, <code>CALRS_SMS_API_KEY</code>, <code>CALRS_SMS_API_SECRET</code>, <code>CALRS_SMS_SENDER</code>, <code>CALRS_SMS_BASE_URL</code>, <code>CALRS_SMS_DAILY_CAP</code>, <code>CALRS_SMS_DEFAULT_COUNTRY_CODE</code>.
admin-sms-trial-warning = <strong>O modo de teste da Twilio está ativado</strong> (<code>CALRS_SMS_TWILIO_TRIAL</code>). Os convidados recebem o modelo predefinido da Twilio <code>sms_appointment_reminders</code> em vez da mensagem real, e apenas números verificados no seu console da Twilio são alcançados. É um recurso de teste para contas de avaliação. Remova a variável antes de aceitar agendamentos.

admin-show-more =
    { $count ->
        [one] Mostrar mais { $count }
       *[other] Mostrar mais { $count }
    }

# Calendar source form: backend picker (templates/source_form.html)

source-form-backend-help = Escolha o protocolo que o seu servidor fala. O EWS é voltado a instalações locais do Exchange 2019/2016/2013.

admin-sms-going-live = <strong>Antes de entrar em produção:</strong> restrinja os países de destino no seu gateway (na Twilio isso se chama Geo Permissions), mantenha a conta pré-paga sem recarga automática, e deixe o captcha ativado. Juntas, essas três medidas limitam quanto uma tentativa de SMS pumping pode custar a você.

troubleshoot-heading = Diagnóstico de disponibilidade

# Host-side form validation errors (src/web/mod.rs)

form-error-team-name-slug-required = O nome e o identificador são obrigatórios.
form-error-team-name-length = O nome não pode passar de 255 caracteres.
form-error-team-description-length = A descrição não pode passar de 5000 caracteres.
form-error-slug-charset = O identificador só pode conter letras minúsculas, números e hifens.
form-error-slug-reserved = Este identificador é reservado. Por favor, escolha outro.
form-error-team-slug-taken = Já existe uma equipe com este identificador.
form-error-title-required = É preciso um título para gerar o identificador.
form-error-event-type-slug-taken = Já existe um tipo de evento com este identificador.
form-error-event-type-slug-taken-team = Já existe um tipo de evento com este identificador nesta equipe.
form-error-event-type-title-required = O título é obrigatório.
form-error-event-type-title-length = O título pode ter no máximo 255 caracteres.
form-error-event-type-duration = A duração deve ser um número inteiro de minutos, de 1 a 1440 (24 horas).
form-error-event-type-number = Intervalos, antecedência mínima, lembrete e convidados adicionais devem ser números inteiros, 0 ou mais.
form-error-event-type-horizon = O horizonte de agendamento deve ser um número inteiro de dias, 0 ou mais. Deixe em branco para não ter limite.
form-error-location-required = Os detalhes do local são obrigatórios (por exemplo, um link de videochamada, um telefone ou um endereço).
form-error-bookable-range-order = A data final deve ser igual ou posterior à data inicial.
form-error-bookable-range-invalid = Informe as datas no formato AAAA-MM-DD.
form-error-not-team-admin = Você não é administrador desta equipe.
form-error-no-account = Nenhum perfil de agendamento encontrado. Por favor, fale com a administração.
form-error-all-fields-required = Todos os campos são obrigatórios.
form-error-encryption = Erro de criptografia.
form-error-connection-failed = A conexão falhou: { $error }. Verifique a URL e as credenciais, ou marque «Pular o teste de conexão» para salvar mesmo assim.

# Settings page flash (src/web/mod.rs)

settings-saved = Configurações salvas.

# Profile settings validation and flash messages (src/web/mod.rs)

settings-error-name-length = O nome deve ter entre 1 e 255 caracteres.
settings-error-username-length = O nome de usuário deve ter pelo menos 2 caracteres.
settings-error-username-taken = Este nome de usuário já está em uso.
settings-error-booking-email = Por favor, informe um endereço de e-mail de agendamento válido.
settings-error-save-failed = Não foi possível salvar as configurações.

# Host-facing error responses (src/web/mod.rs)

error-team-not-found-or-not-admin = Equipe não encontrada, ou você não é administrador dela.
error-team-not-found = Equipe não encontrada.
error-event-type-not-found = Tipo de evento não encontrado.
error-decrypt-failed = Não foi possível descriptografar as credenciais salvas.
error-source-not-found = Fonte não encontrada.
error-source-no-password = Esta fonte não tem senha salva.
error-oauth-invalid-state = Parâmetro de estado inválido. Por favor, tente novamente.
error-oauth-no-code = Nenhum código de autorização recebido.
error-oauth-not-configured = O Google OAuth2 não está configurado.
error-no-scheduling-account = Nenhum perfil de agendamento encontrado.
error-private-event-type-not-found = Tipo de evento privado não encontrado.
error-access-denied = Acesso negado.

# Guest booking-flow errors (src/web/mod.rs)

error-slot-unavailable = Este horário não está mais disponível.
error-slot-too-soon = Este horário não está mais disponível (muito em cima da hora).
error-slot-beyond-horizon = Este horário está além da janela de agendamento.
error-slot-not-yet-bookable = Este horário ainda não está aberto para reservas.
error-invite-required = Este tipo de evento exige um link de convite.
error-invite-invalid = Link de convite inválido.
error-invite-expired = Este link de convite expirou.
error-invite-used = Este link de convite já foi usado.
error-invalid-date = Data inválida.
error-invalid-time = Horário inválido.
error-invalid-date-format = Formato de data inválido.
error-invalid-time-format = Formato de horário inválido.
error-too-many-bookings = Muitas tentativas de agendamento. Por favor, tente novamente em alguns minutos.
error-too-many-requests = Muitas requisições. Por favor, tente novamente mais tarde.
error-no-members-available = Nenhum membro da equipe está disponível para este horário.
error-dynamic-group-public-only = Links de grupo dinâmicos só estão disponíveis para tipos de evento públicos.
error-user-not-found = Usuário não encontrado.

# Booking action error page: titles (templates/booking_action_error.html)

bae-title-captcha = Falha na verificação do captcha
bae-title-invalid-booking = Dados do agendamento inválidos
bae-title-unavailable = Indisponível no momento
bae-title-cannot-approve = Não é possível aprovar este agendamento
bae-title-invalid-link = Link inválido
bae-title-invalid-or-expired = Link inválido ou expirado
bae-title-booking-not-found = Agendamento não encontrado
bae-title-already-approved = Já aprovado
bae-title-already-declined = Já recusado
bae-title-already-cancelled = Já cancelado
bae-title-booking-cancelled = Agendamento cancelado
bae-title-booking-declined = Agendamento recusado

# Booking action error page: bodies

bae-body-go-back = Por favor, volte e tente novamente.
bae-body-unavailable = O organizador não está aceitando mais agendamentos para esta data. Por favor, escolha outra data ou volte mais tarde.
bae-body-resource-gone = Um recurso necessário não está mais disponível neste horário. Peça ao convidado para escolher outro horário.
bae-body-no-claim-token = Nenhum token informado.
bae-body-claim-invalid = Este link não é mais válido.
bae-body-booking-gone = Este agendamento não existe mais.
bae-body-decline-link-invalid = Este link de recusa é inválido, expirou, ou o agendamento já foi processado.
bae-body-cancel-link-invalid = Este link de cancelamento é inválido, expirou, ou o agendamento já foi cancelado.
bae-body-cancel-link-invalid-short = Este link de cancelamento é inválido ou expirou.
bae-body-reschedule-link-invalid = Este link de remarcação é inválido, expirou, ou o agendamento já foi processado.
bae-body-approval-link-invalid = Este link de aprovação é inválido ou expirou.
bae-body-already-approved = Este agendamento já foi aprovado.
bae-body-already-declined = Este agendamento já foi recusado.
bae-body-already-cancelled = Este agendamento já foi cancelado.
bae-body-was-cancelled = Este agendamento foi cancelado.
bae-body-declined-by-host = Este agendamento foi recusado pelo organizador.

# Booking form validation (src/web/mod.rs)

validate-name-length = O nome deve ter entre 1 e 255 caracteres.
validate-email-length = O e-mail deve ter entre 1 e 255 caracteres.
validate-email-invalid = Por favor, informe um endereço de e-mail válido.
validate-notes-length = As observações não podem passar de 5000 caracteres.
validate-date-too-far = Não é possível agendar com mais de um ano de antecedência.

# Additional guests and dynamic group links (src/web/mod.rs)

guests-not-allowed = Este tipo de evento não aceita convidados adicionais.
guests-too-many =
    { $max ->
        [one] Você pode adicionar no máximo um convidado adicional.
       *[other] Você pode adicionar no máximo { $max } convidados adicionais.
    }
guests-invalid-email = E-mail de convidado adicional inválido: { $email }
dynamic-group-min-usernames = Os links de grupo dinâmico exigem pelo menos dois nomes de usuário.
dynamic-group-user-not-found = Usuário “{ $username }” não encontrado.
dynamic-group-user-opted-out = O usuário “{ $username }” não ativou os links de grupo dinâmico.

error-slot-unavailable-member = Este horário não está mais disponível ({ $username } tem um conflito).

# Pending requests: slot hold, expiry and approval re-check (#234)

sms-expired = Pedido expirado: { $event }, { $date } às { $time } ({ $tz }). Sem resposta, escolha outro horário.
email-pending-expired-status = Pedido expirado
email-pending-expired-headline = Seu pedido de agendamento expirou: o organizador não respondeu a tempo. Escolha outro horário, por favor.
email-pending-expired-action = Escolher outro horário
bae-body-host-busy = O organizador (ou um membro necessário da equipe) não está mais livre neste horário. Peça ao convidado para escolher outro horário.
bookings-error-generic = Algo deu errado.
bookings-error-no-bookable-dates = Este tipo de evento não tem mais datas disponíveis, então o convidado não poderia escolher um novo horário. Amplie primeiro o período de reserva.
troubleshoot-detail-pending-request = { $title } (pedido pendente)
etf-pending-blocks-slot = Pedidos pendentes bloqueiam o horário
etf-pending-blocks-slot-help = Enquanto um pedido aguarda sua resposta, ninguém mais pode agendar esse horário, nem neste nem nos seus outros tipos de evento.
etf-pending-expiry = Expiração dos pedidos
etf-pending-expiry-help = Um pedido que você não responder até lá é recusado automaticamente e pedimos ao convidado que escolha outro horário. Ele termina antes se a reunião estiver próxima demais para outra pessoa ainda agendar o horário. Você recebe um lembrete na metade do prazo.
etf-pending-expiry-never = Nunca

etf-pending-expiry-hours =
    { $hours ->
        [one] Após { $hours } hora
       *[other] Após { $hours } horas
    }

# Host, watcher and remaining guest emails (src/email.rs, #209)

email-footer-sent-by = Enviado por
email-sender-via = { $host } via { $instance }
email-date-at-time = { $date } às { $time }
email-detail-phone = Telefone:
email-detail-expires = Expira:
email-detail-new-date = Nova data:
email-detail-new-time = Novo horário:
email-detail-previous = Anterior:
email-detail-requested = Solicitado:
email-detail-originally = Originalmente:
email-detail-organizer = Organizador:
email-detail-booked-by = Agendado por:
email-detail-invited-by = Convidado por:
email-detail-message = Mensagem:
email-action-approve = Aprovar
email-action-decline = Recusar
email-action-pick-new-time = Escolher um novo horário
email-host-approve-line = Aprovar: { $url }
email-host-decline-line = Recusar: { $url }
email-host-approval-dashboard = Acesse o seu painel para confirmar ou recusar este agendamento.
email-host-new-subject = Novo agendamento: { $event }, { $guest } ({ $date })
email-host-new-heading = Novo agendamento!
email-host-new-message = { $guest } agendou um horário com você.
email-host-confirmed-subject = Confirmado: { $event }, { $guest } ({ $date })
email-host-confirmed-heading = Agendamento confirmado
email-host-confirmed-message = Você aprovou o agendamento com { $guest }.
email-host-confirmed-footer = O evento foi adicionado à sua agenda.
email-host-sync-failure-subject = Ação necessária: agenda não atualizada para { $event } ({ $date })
email-host-sync-failure-heading = Sua agenda não foi atualizada
email-host-sync-failure-intro = Este agendamento mudou de horário, mas o calrs não conseguiu atualizar o evento no seu Google Agenda. O convidado tem o novo horário; sua agenda ainda mostra o antigo.
email-host-sync-failure-action = Abra o evento no Google Agenda e mova-o para o horário acima. Mova o evento existente em vez de recriá-lo, senão o link do Google Meet que o convidado já tem deixará de funcionar.
email-writeback-failure-subject = Ação necessária: { $event } ({ $date }) não está na sua agenda
email-writeback-failure-heading = Falta uma reserva na sua agenda
email-writeback-failure-intro = O calrs não conseguiu adicionar esta reserva à sua agenda, mesmo após várias tentativas. A reserva está confirmada e o convidado recebeu o convite.
email-writeback-failure-action = Adicione você mesmo o evento à sua agenda para não perdê-lo e verifique a fonte de agenda no calrs. O calrs continua tentando por mais algumas horas; você não receberá este e-mail novamente para esta reserva.
email-detail-error = Erro:
email-source-failure-subject = Ação necessária: a fonte de agenda "{ $source }" não está sincronizando
email-source-failure-heading = Uma fonte de agenda parou de sincronizar
email-source-failure-intro = O calrs não consegue sincronizar esta fonte de agenda há mais de uma hora. Suas páginas de reserva continuam oferecendo horários, mas eles se baseiam na última sincronização bem-sucedida, então eventos adicionados ou movidos desde então não são considerados.
email-source-failure-action = Verifique a fonte na página Fontes de agenda: a causa costuma ser uma senha expirada ou um acesso revogado. Você só terá notícias desta fonte de novo se ela se recuperar e falhar outra vez.
email-detail-source = Fonte de agenda:
email-detail-failing-since = Falhando desde:
email-host-reminder-subject = Lembrete: { $event }, { $guest } ({ $date })
email-host-reminder-heading = Próximo agendamento
email-host-reminder-message = Lembrete: você tem em breve um agendamento com { $guest }.
email-host-cancel-subject = Cancelado: { $event }, { $guest } ({ $date })
email-host-cancel-message-by-host = Você cancelou este agendamento.
email-host-cancel-message-by-guest = { $guest } cancelou o agendamento.
email-host-approval-subject = Ação necessária: { $event }, { $guest } ({ $date })
email-host-approval-heading = Ação necessária
email-host-approval-message = { $guest } quer agendar um horário com você.
email-host-approval-reminder-subject = Lembrete: { $guest } está aguardando sua resposta ({ $event }, { $date })
email-host-approval-reminder-heading = Lembrete: ação necessária
email-host-approval-reminder-message = { $guest } ainda está aguardando sua resposta. Se você não responder, o pedido será recusado automaticamente em { $deadline }.
email-host-approval-footer = Você também pode gerenciar isso pelo seu painel.
email-host-expired-subject = Expirado: { $event } com { $guest } ({ $date })
email-host-expired-heading = Pedido de agendamento expirado
email-host-expired-message = Ninguém respondeu ao pedido de { $guest } dentro do prazo, então ele foi recusado automaticamente e o convidado foi orientado a escolher outro horário.
email-host-expired-footer = Você pode mudar quanto tempo os pedidos aguardam nas configurações do tipo de evento.
email-host-reschedule-request-subject = Pedido de reagendamento: { $event }, { $guest } ({ $email })
email-host-reschedule-request-message = { $guest } quer reagendar o agendamento.
email-watcher-claim-subject = Disponível para assumir: { $event }, { $guest } ({ $date })
email-watcher-claim-message = Há um novo agendamento disponível para assumir. Clique abaixo para participar como convidado.
email-watcher-claim-link = Assumir este agendamento: { $url }
email-watcher-claim-footer = Você também pode assumi-lo pelo seu painel.
email-claim-confirmed-subject = Agendamento assumido: { $event }, { $guest } ({ $date })
email-claim-confirmed-footer = Você será adicionado como participante desta reunião.
email-attendee-greeting = Olá,
email-attendee-message = Você foi adicionado como participante de um agendamento.
email-attendee-rescheduled-message = Um agendamento do qual você participa foi remarcado para um novo horário.
email-attendee-cancelled-message = Um agendamento do qual você participa foi cancelado.
email-attendee-cancelled-subject = Cancelado: { $event }
email-original-booking-cancelled = Seu agendamento original também foi cancelado.
email-pick-new-time-subject = Reagendamento: { $event }, escolha um novo horário
email-pick-new-time-message = { $host } precisa reagendar o seu agendamento. Escolha um novo horário, por favor.
email-pick-new-time-link = Escolher um novo horário: { $url }
email-rescheduled-message = Seu agendamento foi reagendado por { $host }.
email-reschedule-approved-message = { $host } confirmou o novo horário do seu agendamento.
email-rescheduled-ics-attached-plain = Um convite de calendário atualizado está anexado.
email-rescheduled-ics-attached-html = Um convite de calendário atualizado está anexado a este e-mail.
email-need-to-reschedule = Precisa reagendar? { $url }
email-invite-subject = { $host } convidou você para agendar: { $event }
email-invite-message = { $host } convidou você para agendar: { $event }
email-invite-link = Clique no link abaixo para escolher um horário:
email-invite-action = Escolher um horário
email-cancel-reason-calendar-deleted = O organizador excluiu o evento da agenda.

# Embed snippet generator (templates/embed.html)
embed-page-title = Incorporar — { $title }
embed-heading = Incorporar: { $title }
embed-subtitle = Gere um trecho de código para incorporar este tipo de evento no seu próprio site.
embed-warn-internal = Atenção: este tipo de evento é <strong>interno</strong>. Os visitantes do site incorporado precisarão de um link de convite válido para agendar — o trecho gerado não inclui um. Considere mudar a visibilidade para pública para incorporar diretamente.
embed-warn-private = Atenção: este tipo de evento é <strong>privado</strong>. Os visitantes do site incorporado precisarão de um link de convite válido para agendar — o trecho gerado não inclui um. Considere mudar a visibilidade para pública para incorporar diretamente.
embed-warn-private-team = Atenção: esta equipe é <strong>privada</strong>. Os visitantes do site incorporado não conseguem agendar sem o link de convite da equipe — o trecho gerado não inclui um. Considere tornar a equipe pública para incorporar diretamente.
embed-need-username = Você precisa definir um <strong>nome de usuário</strong> antes de incorporar este tipo de evento — o link de incorporação é { $path }. { $link } e depois volte aqui.
embed-need-username-link = Defina um nome de usuário nas configurações
embed-username-placeholder = usuario
embed-tab-inline = Em linha
embed-tab-floating = Botão flutuante
embed-tab-element = Clique em elemento
embed-layout = Layout
embed-theme = Tema
embed-theme-auto = Automático (segue o visitante)
embed-brand-color = Cor da marca
embed-use-org-color = Usar a cor da organização
embed-button-text = Texto do botão
embed-button-default = Agendar uma reunião
embed-button-position = Posição do botão
embed-pos-bottom-right = Inferior direito
embed-pos-bottom-left = Inferior esquerdo
embed-pos-top-right = Superior direito
embed-pos-top-left = Superior esquerdo
embed-button-colors = Cores do botão
embed-button-fg-placeholder = texto
embed-button-colors-hint = Fundo / texto
embed-show-icon = Mostrar ícone de calendário
embed-element-help = Insira o trecho uma única vez no seu site e depois adicione os atributos data indicados a qualquer elemento clicável (botão, link, div) que deve abrir a janela de agendamento.
embed-snippet = Trecho de código
embed-loading = Carregando…
embed-preview = Pré-visualização ao vivo
embed-preview-back = voltar à pré-visualização
embed-preview-floating-hint = Clique no botão para simular a janela de agendamento
embed-preview-element-hint = Gatilhos de demonstração — no seu site, adicione os atributos data do trecho a qualquer elemento. Clique em um deles para testar a janela:
embed-preview-text-link = ou clique neste link de texto
embed-snippet-attr-comment = Adicione estes atributos a qualquer elemento clicável da sua página:

# Leftovers in partly translated pages (host reschedule, impersonation banner, slots, team settings)
host-resched-when = { $date } às { $start } – { $end }
base-impersonating = Você está personificando { $name }
slots-rescheduling-banner = Reagendando: { $title } (atualmente { $date } às { $time })
slots-invite-required-title = O agendamento exige um link de convite
team-settings-slug-url = Usado na URL da equipe: { $url }
team-event-type-no-teams = Ainda não há equipes.
team-event-type-not-team-admin = Você não é administrador de nenhuma equipe.

# Google Calendar connection errors (src/web/sources.rs)
google-error-not-configured = A integração com o Google Agenda não está configurada. Peça ao seu administrador para configurar as credenciais OAuth2 do Google no painel de administração.
google-error-no-base-url = A URL base pública não está configurada. Defina-a pela variável de ambiente CALRS_BASE_URL ou no painel de administração, em Configurações do sistema, antes de usar os fluxos OAuth2.
google-error-authorization = A autorização do Google falhou: { $error }
google-error-token-exchange = A troca de token falhou: { $error }
google-error-account-email = Não foi possível obter o e-mail da conta Google: { $error }

# Admin panel notices (src/web/admin.rs)
admin-resource-feed-invalid = URL do feed inválida: { $error }
admin-resource-feed-check-failed = A verificação do feed falhou: { $error }
admin-resource-caldav-invalid = URL CalDAV inválida: { $error }
admin-resource-credentials-failed = Não foi possível salvar as credenciais: { $error }
admin-resource-added = Recurso "{ $name }" adicionado. Eventos em cache: { $count }.
admin-resource-updated = Recurso atualizado. Eventos em cache: { $count }.
admin-resource-deleted = Recurso excluído.
admin-resource-not-found = Recurso não encontrado.
admin-resource-synced = Feed sincronizado. Eventos em cache: { $count }.
admin-resource-sync-error = A sincronização falhou: { $error }
admin-resource-no-caldav-url = Nenhuma URL CalDAV configurada, e não foi possível deduzir uma a partir da URL do feed.
admin-resource-no-write-credentials = Nenhuma credencial de escrita disponível (sem conta de serviço, e nenhum membro que autorizou tem uma fonte de calendário correspondente).
admin-resource-write-passed = Teste de escrita bem-sucedido com { $user } (criado: { $created }, limpo: { $cleaned }).
admin-resource-write-verified = verificado
admin-resource-write-unverified = não verificado
admin-resource-write-check-calendar = verifique o calendário do recurso
admin-resource-write-failed = O teste de escrita falhou. Último erro: { $error }
admin-base-url-invalid = A URL base deve ser uma URL http(s) absoluta, por ex. https://cal.example.com
admin-company-link-invalid = O link da empresa deve começar com http:// ou https://
admin-smtp-host-required = O host SMTP é obrigatório.
admin-smtp-from-invalid = Informe um endereço de e-mail de remetente válido.
admin-smtp-port-invalid = A porta SMTP deve ser um número entre 1 e 65535.
admin-smtp-tls-invalid = O modo TLS deve ser "starttls", "tls" ou "none".
admin-smtp-password-required = É necessária uma senha ao configurar o SMTP pela primeira vez.
admin-sms-switch-needs-secret = Para trocar de gateway SMS, é preciso informar a credencial desse gateway.
admin-sms-settings-invalid = Configurações de SMS: { $error }.
admin-sms-sender-format = Um remetente SMS numérico deve estar no formato internacional, por ex. +5511912345678.
admin-sms-not-configured = O SMS não está configurado.
admin-sms-load-failed = Não foi possível carregar a configuração de SMS.
admin-sms-check-accepted = Credenciais aceitas pelo gateway.
admin-sms-bad-number = Esse número de telefone não é utilizável.
admin-sms-test-body = Mensagem de teste do calrs. Seu gateway SMS funciona.
admin-sms-test-accepted = Mensagem de teste aceita pelo gateway.

## Local multi-factor authentication

mfa-title = Autenticação de dois fatores
mfa-invalid = A verificação falhou. Confira sua senha ou código. Cada código só pode ser usado uma vez; espere um novo se necessário. Após muitas tentativas, espere 15 minutos. Se a configuração expirou, comece novamente.
mfa-restart = Voltar ao login
mfa-manage = Gerenciar autenticação de dois fatores
mfa-recovery-help = Guarde estes códigos de recuperação em um lugar seguro. Eles são exibidos apenas uma vez. Cada código substitui um código do aplicativo para um único uso. Os novos códigos substituem todos os anteriores.
mfa-continue = Continuar para o painel
mfa-enabled = A autenticação de dois fatores está ativada.
mfa-disabled = A autenticação de dois fatores está desativada.
mfa-required-help = Seu administrador exige autenticação de dois fatores para contas locais. Você não pode desativá-la.
mfa-code = Código do aplicativo ou código de recuperação
mfa-regenerate = Gerar novos códigos de recuperação
mfa-disable = Desativar autenticação de dois fatores
mfa-enable = Configurar autenticação de dois fatores
mfa-changes-help = As alterações exigem sua senha. Desativar a autenticação ou substituir os códigos também exige um código e encerra suas outras sessões.
mfa-back = Voltar às configurações
mfa-setup-help = Escaneie este QR code com seu aplicativo de autenticação ou digite a chave abaixo. Digite um código de seis dígitos para concluir. A configuração expira após 10 minutos.
mfa-qr-alt = QR code de configuração do aplicativo
mfa-login-help = Digite um código do seu aplicativo de autenticação ou um dos seus códigos de recuperação. Este login expira após 10 minutos.
mfa-totp-code = Código de seis dígitos do aplicativo
mfa-verify = Verificar
mfa-policy-help = Esta política se aplica a contas locais. O SSO usa a MFA do provedor de identidade. Administradores locais precisam configurar MFA antes de alterar esta política. Exigir MFA encerra as sessões locais sem verificação MFA e exige a configuração no próximo login.
mfa-policy = Política de MFA para contas locais
mfa-optional = Opcional
mfa-required = Obrigatória
mfa-save-policy = Salvar política de MFA

# First day of the week (#330)
week-start-label = Primeiro dia da semana
week-start-inherit-site = Usar padrão do site
week-start-inherit-owner = Usar padrão do proprietário

## Booking directory and personal favorites

directory-title = Diretório de reuniões
directory-help = Encontre o link de reunião de um colega ou equipe. Adicione aos favoritos as reuniões que você compartilha com frequência para vê-las no seu painel.
directory-search = Buscar por pessoa, equipe ou título da reunião
directory-find = Buscar
directory-favorites-only = Somente favoritos
directory-favorites = Reuniões favoritas
directory-browse = Explorar diretório
directory-generate = Gerar link de convite
directory-invite-help = Convite de uso único, válido por 7 dias.
directory-add = Adicionar { $title } aos favoritos
directory-remove = Remover { $title } dos favoritos
directory-added = Adicionado aos favoritos.
directory-removed = Removido dos favoritos.
directory-error = Não foi possível concluir esta ação. Atualize a página e tente novamente.
directory-manual-copy = Copie este link manualmente:
directory-empty = Nenhuma reunião encontrada. Tente outra busca.
directory-favorites-empty = Nenhum favorito encontrado. Adicione reuniões aos favoritos no diretório para vê-las aqui.
directory-with-hosts = Com { $names }

## ilia fork: TON payments (docs/ton.md)

# Price on the slot and booking pages
ton-slots-price = Preço: US$ { $usd }
ton-slots-price-approx = (≈ { $ton } TON)
ton-slots-price-note = pago em TON depois de escolher o horário

# Event type form
ton-etf-section = Pagamento em TON
ton-etf-off-note = Os pagamentos em TON não estão configurados neste servidor. Um tipo de evento pago não pode ser agendado até que estejam.
ton-etf-enabled = Agendamento pago
ton-etf-enabled-help = Os convidados pagam em TON logo depois de escolher um horário. O horário fica reservado enquanto pagam, e um agendamento não pago é liberado automaticamente.
ton-etf-price = Preço
ton-etf-price-help = Em USD: de US$ 1 a US$ 10000; o valor em TON é calculado pela cotação no momento do agendamento.
ton-etf-window = Prazo para pagar (minutos)
ton-etf-window-help = De 10 a 240. Deixe em branco para usar o padrão do servidor ({ $minutes } min).
ton-form-error-price = Informe um preço em dólares americanos de 1 a 10000, com no máximo duas casas decimais.
ton-form-error-window = O prazo para pagar deve ser de 10 a 240 minutos.
ton-form-error-team = Tipos de evento de equipe não podem ser pagos.

# Booking error pages
ton-bae-title-unavailable = Não é possível agendar este horário
ton-bae-body-unavailable = O pagamento está temporariamente indisponível, então este horário não pode ser agendado agora. Tente de novo em alguns minutos.
ton-bae-body-too-late = Falta pouco tempo para esta reunião para conseguir pagá-la. Escolha um horário mais tarde.
ton-bae-body-already-open = Você já tem um agendamento não pago com este e-mail. Podemos enviar os links dele para você: lá você pode pagá-lo ou cancelá-lo para liberar o horário, e depois agendar de novo.
ton-bae-body-personal-only = Esta reunião só pode ser agendada na página do próprio anfitrião.
ton-bae-title-unpaid = Agendamento não pago
ton-bae-body-unpaid = Este agendamento não foi pago, então não pode ser aprovado. Para confirmá-lo sem custo, use “Confirmar sem pagamento” na página de agendamentos do seu painel.
ton-bae-body-reschedule-unpaid = Este agendamento não foi pago, então não pode ser remarcado. Pague-o, ou cancele-o e agende outro horário.
ton-bae-body-pay-link-invalid = Este link de pagamento não é válido.

# Payment page
ton-pay-page-title = Pagamento: { $title }
ton-pay-held-until = O horário está reservado para você até { $time } ({ $zone }).
ton-pay-left = faltam %1
ton-pay-amount-label = Valor a pagar
ton-pay-rate = ≈ US$ { $usd } · 1 TON = US$ { $rate } ({ $sources }, { $time } UTC)
ton-pay-open-wallet = Outra carteira
ton-pay-open-tonkeeper = Abrir no Tonkeeper
ton-pay-qr-alt = Código QR com os dados do pagamento
ton-pay-scan = Ou escaneie este código com o app da sua carteira.
ton-pay-qr-alt-tonkeeper = Código QR para o Tonkeeper com os dados do pagamento
ton-pay-scan-tonkeeper = Ou escaneie este código com o Tonkeeper ou com a câmera do celular.
ton-pay-qr-other = Código QR para outra carteira (MyTonWallet, etc.)
ton-pay-qr-tonkeeper = Código QR para o Tonkeeper
ton-pay-address = Endereço
ton-pay-comment = Comentário
ton-pay-copy = Copiar
ton-pay-copied = Copiado
ton-pay-warn-comment = O comentário é obrigatório: é por ele que reconhecemos seu pagamento.
ton-pay-warn-encrypt = Não criptografe o comentário.
ton-pay-warn-token = Pague em TON, não com tokens.
ton-pay-warn-exchange = Pagando a partir de uma corretora? Coloque o código acima no campo memo (comentário).
ton-pay-warn-deadline = Envie o pagamento antes de { $time } ({ $zone }). Um pagamento enviado depois pode não ser considerado.
ton-pay-check = Já paguei, verificar
ton-pay-email = Enviar este link por e-mail
ton-pay-emailed = Enviamos este link para o e-mail usado no agendamento.
ton-pay-email-unavailable = Não foi possível enviar o link. Mantenha esta página aberta ou salve o endereço dela.
ton-pay-checking-now = Estamos verificando seu pagamento. Esta página se atualiza sozinha.
ton-pay-state-waiting = Aguardando seu pagamento.
ton-pay-state-seen = Seu pagamento já aparece na rede. Aguardando que se torne definitivo, o que costuma levar alguns segundos.
ton-pay-state-partial = Recebemos { $paid } TON. Pague os { $rest } TON restantes com o mesmo comentário.
ton-pay-state-checking = O prazo para pagar terminou. Se você já enviou o pagamento, estamos verificando. Esta página se atualiza sozinha.
ton-pay-state-paid = Pagamento recebido. Confirmando seu agendamento…
ton-pay-state-confirmed = Pago. Seu agendamento está confirmado e o e-mail de confirmação está a caminho.
ton-pay-state-waived = Este agendamento não precisa de pagamento. O anfitrião está confirmando.
ton-pay-state-busy = Pagamento recebido, mas este horário não está mais livre. Vamos entrar em contato com você.
ton-pay-state-expired = O prazo para pagar terminou e o horário foi liberado. Se mesmo assim você enviou um pagamento, escreva para nós a partir do e-mail usado no agendamento e faremos o reembolso.
ton-pay-state-late = Seu pagamento chegou depois do prazo, então o agendamento não foi confirmado. Vamos entrar em contato sobre o reembolso. Você também pode escrever para nós a partir do e-mail usado no agendamento.
ton-pay-state-closed = Este agendamento não está mais ativo.
ton-pay-state-revoked = Este endereço de pagamento não é mais usado. Não envie nada para ele e agende de novo.
ton-pay-rebook = Agendar outro horário

# Leaving the embedded widget
ton-exit-title = Horário reservado
ton-exit-body = O horário está reservado para você até { $time } ({ $zone }). Conclua o pagamento para confirmar seu agendamento.
ton-exit-go = Ir para o pagamento

# Dashboard
ton-dash-badge-awaiting = aguardando pagamento · { $amount } TON · até { $time }
ton-dash-badge-partial = pago em parte · { $paid } de { $amount } TON · até { $time }
ton-dash-badge-paid = pago · { $amount } TON
ton-dash-badge-overpaid = pago · { $excess } TON a mais
ton-dash-badge-busy = pago, horário ocupado
ton-dash-badge-confirm-failed = pago, não confirmado · confirme manualmente
ton-dash-badge-refund = { $amount } TON pagos · reembolso devido
ton-dash-badge-waived = confirmado sem pagamento
ton-dash-badge-unpaid = não pago
ton-dash-waive = Confirmar sem pagamento
ton-dash-error-unpaid = Este agendamento não foi pago, então não pode ser confirmado nem remarcado. Use “Confirmar sem pagamento” para confirmá-lo sem custo, ou recuse-o.
ton-dash-error-waive-failed = Não foi possível confirmar o agendamento sem pagamento: ele não está mais aguardando pagamento.
ton-waive-page-title = Confirmar sem pagamento
ton-waive-heading = Confirmar este agendamento sem pagamento?
ton-waive-body = Este agendamento NÃO foi pago ({ $amount } TON, com prazo até { $time }). Se você confirmar, o convidado recebe a reunião de graça, e um pagamento que chegar depois terá de ser reembolsado manualmente.
ton-waive-submit = Confirmar sem custo
ton-waive-back = Voltar aos agendamentos

# Guest emails
ton-email-link-subject = Conclua seu agendamento: { $event }
ton-email-link-message = Você começou a agendar { $event } com { $host }. Conclua seu agendamento na página abaixo antes que o tempo acabe.
ton-email-link-action = Concluir agendamento
ton-email-link-line = Conclua seu agendamento: { $url }
ton-email-expired-subject = Não agendado: { $event }, { $date }
ton-email-expired-message = O pagamento de { $event } não chegou a tempo, então o horário foi liberado. Fique à vontade para escolher outro horário.
ton-email-expired-partial = Recebemos parte do pagamento. Vamos entrar em contato sobre o reembolso.
ton-email-rebook-line = Escolher outro horário: { $url }

# Owner emails
ton-email-row-amount = Valor:
ton-email-row-paid = Recebido:
ton-email-row-excess = Pago a mais:
ton-email-row-transfer = Transferência:
ton-email-row-sender = Remetente:
ton-email-row-tx = Transação:
ton-email-row-detail = Detalhes:
ton-email-amount-value = { $amount } TON ≈ US$ { $usd } (1 TON = US$ { $rate })
ton-email-sender-wallet = { $address } (uma carteira)
ton-email-sender-other = { $address } (não é carteira: uma corretora ou um contrato)
ton-email-dashboard-line = Agendamentos: { $url }
ton-email-dashboard-action = Abrir agendamentos
ton-email-refund-rule = Reembolsos são feitos manualmente a partir da sua carteira: para o endereço do remetente, se for uma carteira; caso contrário, só para um endereço que o convidado pedir a partir do e-mail usado no agendamento, numa mensagem com o link de pagamento ou de cancelamento dele. O código do agendamento, o valor e a transação são públicos e não provam nada.
ton-email-received-subject = Pagamento recebido: { $event }, { $guest } ({ $date })
ton-email-received-heading = Pagamento recebido
ton-email-received-message = { $guest } pagou { $amount } TON. O agendamento está confirmado.
ton-email-alert-subject = Pagamento em TON precisa de atenção: { $what }
ton-email-alert-heading = Um pagamento precisa da sua atenção
ton-alert-partial = pagamento parcial
ton-alert-partial-body = Chegou parte do valor devido. O agendamento continua sem confirmação até o restante chegar; se não chegar, ele é liberado no prazo e o valor recebido precisa ser reembolsado.
ton-alert-overpaid = pagamento a mais
ton-alert-overpaid-body = Chegou um pagamento para um agendamento já pago. Reembolse se valer a pena.
ton-alert-late = pagamento atrasado
ton-alert-late-body = Um pagamento chegou depois do prazo. O agendamento já tinha sido liberado e não pode mais ser confirmado. Reembolse o pagamento, ou peça ao convidado que agende de novo e confirme o novo agendamento sem pagamento.
ton-alert-unmatched = pagamento não reconhecido
ton-alert-unmatched-body = Chegou um pagamento sem um código de agendamento conhecido. Encontre o agendamento a que ele pertence, ou reembolse.
ton-alert-failed = transferência com falha
ton-alert-failed-body = Uma transferência para o endereço de pagamento falhou na rede. Os fundos podem ainda estar na sua carteira: confira a transação no explorador.
ton-alert-not-text = transferência sem comentário legível
ton-alert-not-text-body = Chegou uma transferência com comentário criptografado, um token ou outro conteúdo. Ela nunca é contada automaticamente: confira manualmente.
ton-alert-other = transferência incomum
ton-alert-other-body = Uma transferência não pôde ser processada automaticamente. Confira no registro de pagamentos.
ton-email-problem-subject = Problema com pagamento em TON: { $event } ({ $date })
ton-email-problem-urgent-subject = Urgente: um agendamento pago precisa de uma decisão: { $event } ({ $date })
ton-email-problem-heading = Um agendamento pago precisa da sua atenção
ton-problem-host-busy = O convidado pagou, mas o horário não está mais livre (um evento da agenda ou outro agendamento). O horário fica reservado até o início da reunião. Peça ao convidado um novo horário, confirme o agendamento manualmente, ou recuse-o e reembolse o pagamento.
ton-problem-partial = Só uma parte do valor foi paga, e depois o agendamento expirou, foi cancelado ou recusado, ou foi confirmado sem pagamento. Reembolse o valor recebido, a menos que tenha combinado outra coisa com o convidado.
ton-problem-overpaid = O agendamento está pago e confirmado com mais do que o valor devido. Reembolse o excedente se valer a pena.
ton-problem-refund-due = O agendamento foi pago e depois cancelado ou recusado. Reembolse o pagamento.
ton-problem-confirmed-unpaid = Um agendamento não pago foi encontrado confirmado. Isso nunca deveria acontecer: verifique como foi confirmado.
ton-problem-address-revoked = O endereço de pagamento deste agendamento foi revogado, e o agendamento será liberado.
ton-email-health-subject = Os pagamentos em TON precisam de atenção ({ $kind })
ton-email-health-heading = Os pagamentos em TON precisam de atenção
ton-health-indexer-down = O monitor de pagamentos não consegue acessar o indexador. Os pagamentos não estão sendo verificados, e novos agendamentos pagos são recusados até ele voltar.
ton-health-auth-failed = O indexador recusou a chave de API (errada ou da outra rede). Verifique CALRS_TON_API_KEY.
ton-health-wrong-network = O indexador responde por uma rede diferente da configurada. Nada é creditado nem expira até isso ser corrigido.
ton-health-wallet-inactive = A carteira de recebimento não está ativa. Agendamentos pagos são recusados até ela fazer pelo menos uma transferência de saída.
ton-health-lagging = O monitor de pagamentos está ficando para trás das transferências que chegam ao endereço (talvez spam). Agendamentos não pagos não expiram até ele se atualizar.
ton-health-stuck-finality = Uma transferência está há muito tempo sem se tornar definitiva. O monitor espera por ela antes de continuar lendo.
ton-health-watcher-crashed = O monitor de pagamentos travou várias vezes e continua reiniciando. Verifique o log do servidor.
ton-health-disabled-with-open = Os pagamentos em TON estão desligados enquanto há agendamentos não pagos abertos. Os horários deles serão liberados nos prazos.
ton-health-other-network-open = Há agendamentos abertos em uma rede TON diferente da configurada. Eles serão liberados nos prazos.
ton-health-rate-unavailable = Não há cotação de TON aceitável (fontes ausentes, divergentes ou fora da sua faixa). Agendamentos pagos são recusados até haver uma.
ton-health-capacity = O limite de agendamentos não pagos abertos ou diários foi atingido. Novos agendamentos pagos estão sendo recusados por enquanto.
ton-health-other = O monitor de pagamentos relatou um problema. Verifique o log do servidor.

# TON follow-ups: releases, refunds, contact, resend
ton-resend-submit = Enviar os links por e-mail
ton-resend-title = Confira seu e-mail
ton-resend-done = Se houver um agendamento não pago com este e-mail, enviamos para ele os links de pagamento e de cancelamento.
ton-pay-state-taken = Este horário foi ocupado antes de o agendamento ser pago, por isso o agendamento foi liberado. Não há nada a pagar. Escolha outro horário, por favor.
ton-pay-state-refund = Este agendamento terminou sem ser confirmado. Os { $paid } TON que você pagou serão reembolsados; o anfitrião vai entrar em contato.
ton-pay-contact = Dúvidas? Escreva para { $host }: { $email }.
ton-pay-copy-address = Copiar o endereço
ton-pay-copy-comment = Copiar o comentário
ton-pay-copy-manual = Não foi possível copiar. O texto está selecionado: copie-o manualmente.
ton-email-row-pay-by = Pagar até:
ton-email-taken-message = O horário que você escolheu para { $event } foi ocupado antes de o agendamento ser pago, por isso o agendamento foi liberado. Não há nada a pagar. Fique à vontade para escolher outro horário.
ton-email-refund-message = Recebemos seu pagamento de { $event }, mas não foi possível confirmar o horário, por isso o agendamento foi liberado. { $host } vai reembolsar o pagamento e entrar em contato.
ton-problem-host-busy-unpaid = O horário deste agendamento não pago foi ocupado (outro pedido foi aprovado por cima dele ou surgiu um evento na agenda), por isso o agendamento foi liberado antes do pagamento. Se algo foi recebido, reembolse.
ton-problem-confirm-failed = O convidado pagou, mas o agendamento não pôde ser confirmado automaticamente após várias tentativas (um erro, não um anfitrião ocupado: veja o log do servidor). O horário continua reservado até o início da reunião. Confirme o agendamento manualmente, ou recuse-o e reembolse o pagamento.
ton-health-capacity-near = Um novo agendamento pago ocupou a última vaga aberta ou a última cota do dia. Os próximos serão recusados até que agendamentos sejam pagos ou liberados. Se não for procura real, alguém pode estar segurando horários sem pagar.
ton-health-payment-alerts-held = Chegaram mais transferências para agendamentos sobre os quais você já recebeu um e-mail na última hora. Elas foram registradas sem um e-mail cada: confira o registro de pagamentos.
ton-waive-body-partial = Este agendamento está pago só em parte ({ $paid } de { $amount } TON recebidos, prazo até { $time }). Se você confirmá-lo, o convidado terá a reunião sem pagar os { $rest } TON restantes. Reembolse o valor recebido, a menos que tenham combinado outra coisa.

## Telegram (ilia fork)

tg-when = { $date }, { $time } ({ $tz })
tg-in-minutes =
    { $count ->
        [one] em { $count } minuto
       *[other] em { $count } minutos
    }
tg-in-hours =
    { $count ->
        [one] em { $count } hora
       *[other] em { $count } horas
    }
tg-in-days =
    { $count ->
        [one] em { $count } dia
       *[other] em { $count } dias
    }
tg-reason = Motivo: { $reason }
tg-link-line = { $label }: { $url }
tg-guest-confirmed = Agendamento confirmado: { $event }, { $when }. Anfitrião: { $host }.
tg-guest-pending = Solicitação enviada: { $event }, { $when }. Você receberá a resposta do anfitrião aqui.
tg-guest-approved = Sua solicitação foi confirmada: { $event }, { $when }.
tg-guest-reschedule-approved = Seu novo horário foi confirmado: { $event }, { $when }.
tg-guest-declined = Sua solicitação foi recusada: { $event }, { $when }.
tg-guest-cancelled-by-host = O anfitrião cancelou: { $event }, { $when }.
tg-guest-cancelled-by-guest = Você cancelou seu agendamento: { $event }, { $when }.
tg-guest-rescheduled = Agendamento remarcado: { $event } agora é { $when }.
tg-guest-reschedule-pending = Novo horário solicitado: { $event }, { $when }. Você receberá a resposta do anfitrião aqui.
tg-guest-reschedule-requested = O anfitrião pede que você escolha outro horário para { $event }. Era: { $when }.
tg-guest-reminder = Lembrete: { $event } começa { $in }, { $when }.
tg-guest-expired = Solicitação expirada: { $event }, { $when }. O anfitrião não respondeu a tempo; agende outro horário, por favor.
tg-button-cancel = Cancelar agendamento
tg-button-reschedule = Remarcar
tg-button-calendar = Adicionar ao calendário
tg-button-pick-time = Escolher novo horário
tg-button-rebook = Agendar outro horário
tg-button-bookings = Abrir agendamentos
tg-host-new-booking = Novo agendamento: { $event }, { $when }. Convidado: { $guest }, { $email }.
tg-host-approval-request = Solicitação para aprovar: { $event }, { $when }. Convidado: { $guest }, { $email }.
tg-host-reschedule-approval = Novo horário para aprovar: { $event }, { $when }. Convidado: { $guest }, { $email }.
tg-host-rescheduled = { $guest } remarcou { $event } para { $when }.
tg-host-cancelled = { $guest } cancelou: { $event }, { $when }.
tg-host-guest-linked = { $guest } receberá notificações no Telegram sobre { $event }, { $when }: { $username }.
tg-host-guest-linked-differs = Informado no formulário: { $entered }.
tg-host-no-username = sem nome de usuário
tg-bot-help = Este bot envia notificações sobre agendamentos em { $site }. Para ativá-las, abra o link da sua página de confirmação ou do seu e-mail; em um agendamento pago, o link fica na página de pagamento dele. /stop as desativa. Quando um agendamento está vinculado a este chat, você também pode escrever aqui ao anfitrião.
tg-bot-linked-guest = Pronto: as notificações deste agendamento chegarão aqui.
tg-bot-linked-host = Pronto: as notificações de anfitrião para { $name } chegarão aqui.
tg-bot-link-invalid = Este link não funciona mais: ele vale em um só chat do Telegram e só até o fim da reunião.
tg-bot-link-replaced = Este link foi substituído. Abra de novo a página de pagamento do seu agendamento e use o link do Telegram que está lá.
tg-bot-rate-limited = Tentativas demais. Tente novamente mais tarde.
tg-bot-stopped = As notificações estão desativadas. Para ativá-las de novo para um agendamento, abra outra vez o link dele no e-mail de confirmação; anfitriões criam um novo link em Perfil e configurações → Telegram.
tg-bot-not-linked = Este chat não recebe notificações.
tg-cmd-help = Como este bot funciona
tg-cmd-stop = Desativar notificações
tg-book-label = Telegram
tg-book-placeholder = @usuario
tg-book-help-optional = Depois de agendar, você pode ativar as notificações no Telegram.
tg-book-help-required = Depois de agendar, abra o link do Telegram para receber notificações.
tg-book-invalid-title = Confira seu usuário do Telegram
tg-book-invalid = Informe um usuário do Telegram como @nome (letras, números e _, de 4 a 32 caracteres).
tg-book-required = Informe seu usuário do Telegram.
tg-confirmed-title = Receba notificações no Telegram
tg-confirmed-body = Abra o bot e toque no botão na parte de baixo do chat: as notificações deste agendamento chegarão lá.
tg-confirmed-button = Abrir Telegram
tg-email-button = Notificações no Telegram
tg-email-plain = Receba notificações no Telegram: { $url }
tg-settings-nav = Notificações do Telegram
tg-settings-title = Telegram
tg-settings-intro = Receba as notificações de anfitrião no seu próprio chat do Telegram: novos agendamentos, solicitações para aprovar, cancelamentos e remarcações dos convidados.
tg-settings-off = O Telegram não está configurado neste servidor.
tg-settings-no-bot-name = O bot ainda não está pronto. Tente novamente em um minuto.
tg-settings-linked = As notificações de anfitrião vão para { $username }. Vinculado: { $date }.
tg-settings-not-linked = Seu Telegram não está vinculado.
tg-settings-link = Vincular meu Telegram
tg-settings-link-open = Abrir o Telegram
tg-settings-link-expires = No chat, toque no botão na parte de baixo. O link vale uma vez dentro de 15 minutos.
tg-settings-link-limited = Links demais nesta hora. Tente novamente mais tarde.
tg-settings-unlink = Desvincular
tg-settings-modes = Telegram do convidado por tipo de reunião
tg-settings-modes-help = Opcional ou obrigatório: o formulário pede o Telegram do convidado e a confirmação oferece o link para o bot.
tg-settings-modes-none = Nenhum tipo de reunião para configurar.
tg-settings-mode-off = Desativado
tg-settings-mode-optional = Opcional
tg-settings-mode-required = Obrigatório
tg-settings-save = Salvar
tg-settings-saved = Salvo.
tg-settings-team = Equipe { $team }
tg-dashboard-label = Telegram { $username }
tg-dashboard-entered = (informado: { $entered })
tg-dashboard-not-linked = (ainda não vinculado)
tg-bot-already-linked = Já está ativado: as notificações deste agendamento chegam a este chat.
tg-bot-link-invalid-host = Este link expirou: links das configurações valem uma vez dentro de 15 minutos. Crie um novo em Perfil e configurações → Telegram.
tg-settings-linked-no-username = As notificações de anfitrião vão para o seu chat do Telegram. Vinculado: { $date }.
tg-bot-description = Este bot envia notificações sobre os seus agendamentos em { $site }: confirmações, alterações e lembretes. Toque no botão abaixo para ativá-las para o seu agendamento. /stop as desativa.
tg-bot-short-description = Notificações de agendamentos de { $site }.
tg-button-join = Entrar

## Telegram: TON payments (ilia fork; docs/ton.md)

tg-guest-payment-due = Seu agendamento aguarda pagamento: { $event }, { $when }. Valor: { $amount } TON (≈ US$ { $usd }). Pague até { $deadline }; caso contrário, o horário será liberado.
tg-guest-payment-partial = Parte do pagamento de { $event }, { $when } chegou: { $paid } de { $amount } TON. Pague os { $rest } TON restantes até { $deadline }; caso contrário, o horário será liberado.
tg-guest-payment-received = Pagamento recebido, seu agendamento está confirmado: { $event }, { $when }. Anfitrião: { $host }.
tg-guest-payment-late = Um pagamento de { $value } TON por { $event }, { $when } chegou depois do prazo, por isso não confirmou o agendamento. { $host } vai entrar em contato sobre o reembolso.
tg-guest-payment-expired = O prazo para pagar { $event }, { $when } acabou, por isso o horário foi liberado. Você pode agendar outro horário.
tg-guest-payment-taken = O horário que você escolheu para { $event }, { $when } foi ocupado antes de o agendamento ser pago, por isso o agendamento foi liberado. Você não precisa pagar nada. Você pode agendar outro horário.
tg-guest-payment-refund = Recebemos seu pagamento de { $event }, { $when }, mas não foi possível confirmar o horário, por isso o agendamento foi liberado. { $host } vai reembolsar o pagamento e entrar em contato.
tg-guest-payment-refund-part = Parte do pagamento já tinha chegado: { $host } vai entrar em contato sobre o reembolso.
tg-guest-payment-held = Recebemos seu pagamento de { $event }, { $when }, mas não foi possível confirmar o agendamento automaticamente. { $host } vai entrar em contato.
tg-button-pay = Pagar
tg-host-payment-received = Pago: { $event }, { $when }. Convidado: { $guest }, { $email }. Recebidos { $paid } TON (≈ US$ { $usd }); o agendamento está confirmado.
tg-host-payment-problem = Pagamento requer atenção: { $event }, { $when }. Convidado: { $guest }, { $email }.
tg-host-payment-transfer = Transferência: { $value } TON.
tg-host-payment-amounts = Recebidos { $paid } de { $amount } TON.
tg-host-payment-guest-telegram = Telegram do convidado: { $username }.

## ilia fork: booking flow v2 (docs/ton.md, docs/operations.md)
troubleshoot-label-busy = Ocupado
ton-etf-currency = Moeda
ton-etf-currency-ton = TON
ton-etf-currency-usd = USD (convertido em TON)
ton-etf-price-help-ton = Em TON: de 1 a 100000; o convidado paga exatamente esse valor (100 TON se ficar em branco).
ton-etf-usd-no-rates = As cotações não estão configuradas neste servidor (CALRS_TON_RATE_MIN_USD e CALRS_TON_RATE_MAX_USD), então um preço em USD não pode ser agendado. Informe o preço em TON.
ton-form-error-price-ton = Informe um preço em TON de 1 a 100000, com no máximo duas casas decimais.
ton-form-error-currency = Escolha TON ou USD como moeda do preço.
ton-form-error-telegram = Para o Telegram do convidado, escolha desativado, opcional ou obrigatório.
ton-etf-telegram = Telegram do convidado
ton-etf-telegram-help = Obrigatório por padrão em um agendamento pago: assim o convidado recebe lembretes de pagamento e pode ser contatado pelo Telegram. Você pode torná-lo opcional ou desativá-lo.
ton-slots-price-ton = Preço: { $ton } TON
ton-email-amount-value-ton = { $amount } TON
tg-guest-payment-due-ton = Seu agendamento aguarda pagamento: { $event }, { $when }. Valor: { $amount } TON. Pague até { $deadline }; caso contrário, o horário será liberado.
tg-host-payment-received-ton = Pago: { $event }, { $when }. Convidado: { $guest }, { $email }. Recebidos { $paid } TON; o agendamento está confirmado.
ton-pay-renewed = O prazo foi prorrogado ({ $n } de { $max }).
ton-dash-badge-renewed = prazo prorrogado { $n } de { $max }
ton-email-renewed-subject = Seu horário continua reservado: { $event }
ton-email-renewed-message = Ainda não recebemos o pagamento de { $event } com { $host }, então seu horário continua reservado até { $deadline }. Se você já pagou, não precisa fazer nada: o pagamento será contabilizado. Caso contrário, pague até lá na página abaixo ou cancele o agendamento se seus planos mudaram.
tg-guest-payment-renewed = O pagamento de { $event }, { $when } ainda não chegou, então o horário continua reservado para você até { $deadline }. Pague os { $rest } TON restantes até lá; caso contrário, o horário será liberado. Se você já pagou, não precisa fazer nada: o pagamento será contabilizado.

## ilia fork: messages with guests (docs/operations.md)
msg-page-title = Mensagens
msg-back = Agendamentos
msg-guest = Convidado: { $guest }
msg-sent = Mensagem enviada.
msg-empty = Ainda não há mensagens.
msg-label = Mensagem para o convidado
msg-help-email = O convidado recebe por e-mail do endereço do sistema; as respostas dele aparecem aqui e no seu Telegram.
msg-help-no-email = O e-mail não está configurado neste servidor.
msg-help-telegram = O convidado vinculou o Telegram e recebe lá também.
msg-help-no-telegram = O convidado não vinculou o Telegram.
msg-help-limits = No máximo 20 mensagens por agendamento por dia, 5 delas por e-mail.
msg-send = Enviar
msg-link = Mensagens
msg-link-count = Mensagens ({ $count })
msg-from-host = Anfitrião
msg-from-guest = Convidado
msg-from-attendee = Participante: { $address }
msg-from-other = Outro endereço, não o do convidado: { $address }
msg-via-dashboard = painel
msg-via-mcp = agente
msg-via-telegram = Telegram
msg-status-email-queued = e-mail na fila
msg-status-email-sent = e-mail enviado
msg-status-email-failed = e-mail não entregue
msg-status-telegram-queued = Telegram na fila
msg-status-telegram-sent = enviado no Telegram
msg-status-telegram-failed = não entregue no Telegram
msg-error-empty = Escreva uma mensagem primeiro.
msg-error-too-long = Uma mensagem pode ter no máximo 2000 caracteres.
msg-error-limit = O limite diário de mensagens deste agendamento foi atingido. Tente novamente amanhã.
msg-error-no-channel = Não é possível contatar o convidado: o e-mail não está configurado neste servidor e o convidado não vinculou o Telegram.
msg-error-closed = Só é possível enviar mensagens em agendamentos pendentes ou confirmados, até uma semana depois da reunião.
msg-email-subject = Mensagem de { $host }: { $event }, { $date }
msg-email-intro = { $host } enviou uma mensagem sobre { $event }:
msg-email-footer = Para responder a { $host }, responda a este e-mail.
tg-guest-host-message = Mensagem de { $host } sobre { $event }, { $when }:
tg-guest-reply-hint = Para responder, escreva sua resposta aqui.
tg-host-guest-message = Mensagem de { $guest } ({ $email }) sobre { $event }, { $when }:
tg-host-reply-hint = Responda a esta mensagem para responder ao convidado.
tg-bot-message-sent = Sua mensagem foi repassada ao anfitrião.
tg-bot-message-pick-booking = Há vários agendamentos vinculados a este chat. Responda a uma mensagem sobre o agendamento desejado.
tg-bot-message-closed = Este agendamento não aceita mais mensagens.
tg-bot-message-after-payment = Você poderá escrever ao anfitrião depois que o agendamento for pago.
tg-bot-message-limit = Mensagens demais. Tente novamente mais tarde.
tg-bot-reply-sent = Enviado ao convidado.
tg-bot-reply-not-linked = Este convidado não vinculou o Telegram, então a resposta não foi enviada. Escreva pelo agendamento no painel.
tg-bot-reply-not-allowed = Resposta não enviada: o agendamento não é seu ou não aceita mais mensagens.
msg-error-internal = Não foi possível salvar a mensagem, então nada foi enviado. Tente novamente.
msg-link-new = Mensagens ({ $count } novas)
msg-recent-title = Reuniões recentes
msg-recent-help = Reuniões que já começaram ou terminaram na última semana. Você ainda pode trocar mensagens com os convidados.
tg-bot-message-sent-shortened = Sua mensagem foi repassada ao anfitrião, encurtada para { $max } caracteres.
tg-bot-reply-too-long = Resposta não enviada: uma mensagem pode ter no máximo { $max } caracteres.
tg-bot-reply-empty = Resposta não enviada: ela não tem texto visível.
tg-bot-reply-failed = Não foi possível salvar a resposta, então ela não foi enviada. Tente novamente.
troubleshoot-not-synced = Os calendários só são lidos de { $from } a { $until }; eventos fora desses dias não são carregados, por isso nenhum aparece aqui.
event-type-form-horizon-capped =
    { $days ->
        [one] Este servidor oferece horários com no máximo { $days } dia de antecedência, seja qual for o horizonte de agendamento.
       *[other] Este servidor oferece horários com no máximo { $days } dias de antecedência, seja qual for o horizonte de agendamento.
    }

## ilia fork: the system mailbox (src/inbox)
msg-help-email-no-inbox = O convidado recebe por e-mail do endereço do sistema. Respostas por e-mail não são lidas neste servidor.
msg-via-email = e-mail
msg-email-footer-no-reply = Esta mensagem foi enviada pelo sistema de agendamento em nome de { $host }; as respostas não são lidas.
tg-host-guest-email = E-mail de { $guest } ({ $email }) sobre { $event }, { $when }:
tg-host-attendee-email = E-mail de { $sender }, participante adicional da reserva de { $guest } ({ $email }), sobre { $event }, { $when }:
tg-host-other-email = E-mail de outro endereço, não o do convidado: { $sender }, na conversa da reserva de { $guest } ({ $email }) sobre { $event }, { $when }:
booking-blocked-body-system = O anfitrião exige pelo menos { $minutes } minutos de antecedência. Se não puder comparecer, escreva para <a href="{ $href }">{ $address }</a>.
booking-blocked-body-no-reply = O anfitrião exige pelo menos { $minutes } minutos de antecedência. Se não puder comparecer, avise o anfitrião de outra forma.

## ilia fork: passkeys and security keys (docs/passkeys-plan.md)

ilia-passkey-sign-in = Entrar com chave de acesso
ilia-mfa-login-help-passkey = Confirme este acesso com sua chave de acesso ou chave de segurança. O acesso expira em 10 minutos.
ilia-mfa-use-totp = Usar código do aplicativo
ilia-mfa-use-recovery = Usar código de recuperação
ilia-mfa-use-passkey = Usar chave de acesso
ilia-mfa-use-passkey-instead = Usar uma chave de acesso ou de segurança
ilia-mfa-totp-login-help = Digite o código de seis dígitos do seu aplicativo autenticador. O acesso expira em 10 minutos.
ilia-mfa-recovery-code = Código de recuperação
ilia-mfa-recovery-login-help = Digite um dos códigos de recuperação que você salvou. Cada código funciona uma única vez. O acesso expira em 10 minutos.
ilia-passkey-unsupported = Este navegador não aceita chaves de acesso nem chaves de segurança. Escolha outro método abaixo ou abra esta página em um navegador atualizado.
ilia-passkey-noscript = Chaves de acesso precisam de JavaScript. Ative-o para este site ou escolha outro método abaixo.
ilia-passkey-cancelled = A solicitação foi cancelada ou expirou. Tente de novo ou escolha outro método.
ilia-passkey-invalid = Não foi possível verificar a chave de acesso ou a chave de segurança, ou a solicitação expirou. Tente de novo ou escolha outro método.
ilia-passkey-key-type = Este navegador não consegue ler este tipo de chave, então ela não pode ser adicionada aqui. Tente outro navegador, como uma versão atualizada do Firefox ou do Chrome, ou escolha outro método.
ilia-passkey-wrong-site = As chaves de acesso só funcionam em { $origin }. Abra esta página nesse endereço e tente de novo, ou escolha outro método.
ilia-mfa-enroll-help = Escolha como você vai confirmar cada acesso. Uma chave de acesso ou de segurança é a opção mais segura: ela só funciona neste site, então uma cópia falsa da página não consegue usá-la.
ilia-passkey-add-security-key = Adicionar uma chave de segurança
ilia-passkey-add-device = Adicionar uma chave de acesso neste dispositivo ou celular
ilia-passkey-kinds-help = Uma chave de segurança é uma chave USB ou NFC, como uma YubiKey. Uma chave de acesso neste dispositivo ou celular usa Touch ID, Face ID, Windows Hello ou o bloqueio de tela do celular e pode ser sincronizada com seus outros dispositivos.
ilia-mfa-use-app-instead = Usar um aplicativo autenticador
ilia-passkey-name = Nome da chave
ilia-passkey-name-help = Opcional, por exemplo “YubiKey do chaveiro” ou “MacBook”. Até 64 caracteres.
ilia-passkey-default-security-key = Chave de segurança { $n }
ilia-passkey-default-device = Chave de acesso { $n }
ilia-passkey-register-help = Toque em um botão e siga o navegador: insira e toque a chave de segurança, ou confirme com Touch ID, Face ID, Windows Hello ou seu celular.
ilia-passkey-exists = Esta chave já está registrada.
ilia-mfa-recovery-help = Guarde estes códigos de recuperação em um lugar seguro; eles aparecem só uma vez. Cada código substitui uma chave de acesso ou um código do aplicativo em um acesso. Novos códigos substituem todos os anteriores.
ilia-mfa-status-on = A autenticação em dois fatores está ativada.
ilia-mfa-status-off = A autenticação em dois fatores está desativada.
ilia-mfa-setup-intro = Adicione uma segunda etapa a cada acesso: uma chave de acesso ou de segurança (YubiKey, Touch ID, Face ID, Windows Hello, seu celular) ou um aplicativo autenticador.
ilia-passkey-list = Chaves de acesso e chaves de segurança
ilia-passkey-none = Nenhuma chave de acesso ou de segurança ainda.
ilia-passkey-kind-hardware = Chave física
ilia-passkey-kind-synced = Chave de acesso sincronizada
ilia-passkey-added = Adicionada em { $date }
ilia-passkey-last-used = Último uso em { $date }
ilia-passkey-never-used = Ainda não usada
ilia-passkey-other-site = Registrada para { $rp_id }; não funciona neste endereço do site.
ilia-passkey-rename = Renomear
ilia-passkey-delete = Remover
ilia-passkey-add = Adicionar uma chave de acesso ou de segurança
ilia-passkey-new-name = Novo nome
ilia-passkey-limit = Você atingiu o número máximo de chaves ({ $max }). Remova uma para adicionar outra.
ilia-passkey-backup-advice = Adicione uma segunda chave e guarde-a em um lugar seguro, para que perder uma chave não bloqueie seu acesso.
ilia-passkey-unavailable = As chaves de acesso estão desativadas: o endereço público do servidor (CALRS_BASE_URL) não é um endereço https://. Fale com o administrador. As chaves já adicionadas continuam na lista e podem ser removidas.
ilia-mfa-totp-title = Aplicativo autenticador
ilia-mfa-totp-on = Um aplicativo autenticador está configurado.
ilia-mfa-totp-off = Nenhum aplicativo autenticador configurado.
ilia-mfa-totp-add = Configurar aplicativo autenticador
ilia-mfa-totp-remove = Remover aplicativo autenticador
ilia-mfa-recovery-title = Códigos de recuperação
ilia-mfa-recovery-left =
    { $count ->
        [one] Resta { $count } código de recuperação
       *[other] Restam { $count } códigos de recuperação
    }
ilia-mfa-last-factor = A autenticação em dois fatores é obrigatória, então seu último método de acesso não pode ser removido. Adicione outro primeiro.
ilia-mfa-last-factor-off = Este é seu último método: removê-lo desativa a autenticação em dois fatores e apaga seus códigos de recuperação.
ilia-mfa-changes-help = Cada alteração aqui exige sua senha e uma chave de acesso ou um código, e encerra suas outras sessões.
ilia-mfa-confirm-title = Confirme que é você
ilia-mfa-confirm-help = Digite sua senha e confirme com uma chave de acesso ou um código.
ilia-passkey-confirm = Confirmar com chave de acesso
ilia-mfa-confirm-code = Confirmar com código
ilia-mfa-action-passkey-add = Você está adicionando uma chave de acesso ou de segurança.
ilia-mfa-action-passkey-rename = Você está renomeando a chave “{ $name }”.
ilia-mfa-action-passkey-delete = Você está removendo a chave “{ $name }”.
ilia-mfa-action-totp-add = Você está configurando um aplicativo autenticador.
ilia-mfa-action-totp-remove = Você está removendo o aplicativo autenticador.
ilia-mfa-action-regenerate = Você está substituindo todos os códigos de recuperação.
ilia-mfa-action-policy = Você está definindo a política de dois fatores das contas locais como:
ilia-mfa-policy-continue = Continuar

## ilia fork: the instance name (CALRS_BRAND_NAME) and the error page (src/web/error_page.rs)
ilia-login-subtitle = Entre na sua conta do { $brand }
ilia-register-subtitle = Cadastre uma nova conta do { $brand }
ilia-error-not-found = Não encontrado
ilia-error-not-found-body = Não há nada neste endereço. Confira o link.
ilia-error-gone = Este link não é mais válido
ilia-error-bad-request = Solicitação inválida
ilia-error-forbidden = Acesso restrito

# ilia fork: TON price by demand (the ladder)
ton-slots-ladder-now = Agora: { $ton } TON
ton-slots-ladder-now-free = Agora: grátis, o anfitrião confirma o pedido
ton-slots-ladder-locked = O preço fica fixado quando você reserva.
ton-slots-ladder-summary-free = Grátis enquanto a agenda está vazia, depois de { $from } a { $to } TON conforme ela enche.
ton-slots-ladder-summary = De { $from } a { $to } TON, conforme a agenda está cheia.
ton-slots-ladder-all-free = Grátis; o anfitrião confirma cada pedido.
ton-slots-ladder-fee = A taxa da rede é paga pela sua carteira.
ton-quote-title = O preço mudou
ton-quote-was = Foi mostrado a você { $ton } TON.
ton-quote-was-free = Foi mostrada a você uma reserva grátis.
ton-quote-now = O preço agora: { $ton } TON.
ton-quote-now-free = Agora é grátis: o anfitrião confirma o pedido.
ton-quote-why = A agenda ou os preços mudaram desde que a página foi carregada. Nada foi reservado ainda.
ton-quote-why-free-used = Você já teve uma reserva grátis recentemente, então esta reserva é paga. Nada foi reservado ainda.
ton-quote-confirm-help = Confirme o preço. Nada foi reservado ainda.
ton-quote-confirm = Reservar por { $ton } TON
ton-quote-confirm-free = Pedir grátis
ton-bae-body-free-used = Você já teve uma reserva grátis recentemente, então esta não pode ser grátis. Tente novamente mais tarde.
ton-form-error-mode = Escolha um preço fixo ou o preço pela demanda.
ton-etf-mode = Preço
ton-etf-mode-fixed = Preço fixo
ton-etf-mode-ladder = Pela demanda (a escada de preços do site, em TON)
ton-etf-ladder-now = Escada atual:
ton-etf-ladder-help = O preço é o degrau do número de suas próximas reservas nos próximos dias (confirmadas ou pagas, pedidos grátis aguardando sua aprovação e reservas de equipe que você conduz; as não pagas não contam): grátis no início (você confirma cada reserva grátis), depois mais alto conforme sua agenda enche. Os convidados veem o preço atual e pagam o preço mostrado. A escada é definida pelo administrador.

# ilia fork: the TON settings page (/dashboard/admin/ton)
nav-admin-ton = Pagamentos TON
ton-etf-ladder-edit = Editar a escada
## ilia-ov-ton
ton-admin-debug-tg-saved-locked = Nada mudou: o usuário do Telegram do convidado está bloqueado.
dbg-err-requote = O preço mudou duas vezes durante a reserva. Nada foi reservado: tente de novo.
ton-admin-page-title = Pagamentos TON
ton-admin-heading = Pagamentos TON
ton-admin-intro = Estas configurações valem para os pagamentos TON deste servidor. Vence um valor definido no ambiente do servidor, depois um salvo aqui ou pelo config apply, depois o padrão.
ton-admin-saved-live = Salvo. As novas configurações valem a partir de agora; faturas abertas mantêm seus valores e prazos.
ton-admin-saved-off = Salvo. Os pagamentos estão desligados neste servidor (CALRS_TON_NETWORK não está definido); as configurações valem quando eles forem ligados.
ton-admin-saved-restart = Salvo. As configurações valem depois que o calrs reiniciar.
ton-admin-saved-invalid = Salvo, mas as configurações do servidor são inválidas no conjunto, então os pagamentos continuam desligados. Veja o status abaixo.
ton-admin-saved-none = Nada mudou.
ton-admin-errors = Nada foi salvo: corrija os campos marcados abaixo.
ton-admin-status = Status
ton-admin-status-on = Os pagamentos estão ligados
ton-admin-status-off = Os pagamentos estão desligados
ton-admin-network = Rede
ton-admin-address = Endereço da carteira
ton-admin-address-raw = Forma bruta
ton-admin-indexer = Indexador
ton-admin-watcher = Monitor
ton-admin-watcher-ready = pronto

## ilia-ov3-ton
ton-admin-notready-wallet = a carteira de recebimento não está ativa (ou ainda não foi verificada)
ton-admin-notready-network = o indexador está noutra rede (ou ainda não foi verificado)
ton-admin-notready-stale = o monitor não concluiu nenhum passo nos últimos 2 minutos
ton-admin-off-unset = CALRS_TON_NETWORK não está definida

ton-admin-watcher-not-ready = não está pronto: { $reason }
ton-admin-last-step = último passo
ton-admin-open-invoices = Faturas abertas
ton-admin-api-key = Chave de API do indexador
ton-admin-coingecko-key = Chave do CoinGecko
ton-admin-secret-credentials = definida (credenciais do systemd)
ton-admin-secret-env = definida (ambiente)
ton-admin-not-set = não definido
ton-admin-env-only = A rede, o endereço da carteira, o indexador e as chaves de API são definidos só no ambiente do servidor e nas credenciais do systemd, nunca nesta página.
ton-admin-src-env = definido pelo ambiente ({ $var })
ton-admin-src-apply = definido pelo config apply
ton-admin-src-panel = definido aqui
ton-admin-src-default = padrão
ton-admin-locked-env = Para mudar aqui, tire { $var } do ambiente do servidor e reinicie o calrs.
ton-admin-locked-apply = Mude no documento do config apply, ou tire da seção ton dele para passar a esta página.
ton-admin-default-hint = Deixe vazio para o padrão: { $value }.
ton-admin-blank-default = Deixe vazio para nenhum.
ton-admin-group-pricing = Preço pela demanda
ton-admin-group-timing = Prazos das faturas
ton-admin-group-rate = Câmbio (preços em USD)
ton-admin-group-alerts = Alertas
ton-admin-f-ladder = Escada (TON pelo número de reservas)
ton-admin-f-free_per_guest_days = Uma reserva grátis por convidado em (dias, 0 = sem limite)
ton-admin-f-window_min = Prazo para pagar (minutos)
ton-admin-f-grace_min = Tolerância após o prazo (minutos)
ton-admin-f-fuse_hours = Margem de segurança após a tolerância (horas)
ton-admin-f-renew_min_lead_hours = Renovar um prazo não pago se a reunião estiver pelo menos a esta distância (horas)
ton-admin-f-renew_window_min = Prazo renovado (minutos)
ton-admin-f-max_renewals = Renovações por fatura
ton-admin-f-underpay_tolerance_ton = Pagamento a menos aceito (TON)
ton-admin-f-rate_min_usd = Menor cotação aceita (USD por TON)
ton-admin-f-rate_max_usd = Maior cotação aceita (USD por TON)
ton-admin-f-rate_max_spread_pct = Maior diferença entre as fontes (%)
ton-admin-f-rate_max_age_min = Cotação mais antiga aceita (minutos)
ton-admin-f-rate_max_jump_pct = Maior salto em relação à última cotação (%)
ton-admin-f-alert_email = E-mail dos alertas (vazio: todos os administradores)
ton-admin-ladder-help = Degraus separados por vírgulas: o preço com 0, 1, 2… reservas confirmadas nos próximos dias; o último degrau é o teto. "free" só no começo: uma reserva grátis espera a aprovação do dono.
ton-admin-ladder-row = Reservas: %1
ton-admin-ladder-add = Adicionar um degrau
ton-admin-ladder-remove = Remover
ton-admin-free = grátis
ton-admin-preview = Prévia
ton-admin-preview-button = Prévia da escada
ton-admin-previewing = Uma prévia da escada digitada acima. Nada foi salvo ainda.
ton-admin-ladder-invalid = A escada em vigor é inválida: { $error }
ton-admin-preview-n = Reservas futuras
ton-admin-preview-price = Preço
ton-admin-preview-or-more = { $n } ou mais
ton-admin-my-demand = Suas reservas futuras agora: { $n }. Seu preço da escada agora: { $price }.
ton-admin-types = Tipos de evento com preço
ton-admin-types-none = Nenhum tipo de evento tem preço.
ton-admin-type = Tipo de evento
ton-admin-type-owner = Dono
ton-admin-type-price = Preço
ton-admin-type-now = Agora
ton-admin-mode-ladder = pela demanda
ton-admin-type-off = preço desligado
ton-admin-type-below-ceiling = No teto da escada ou abaixo: um preço "a qualquer hora" costuma ficar acima.
ton-admin-save = Salvar
ton-admin-audit = Mudanças recentes
ton-admin-audit-none = Nenhuma mudança ainda.
ton-admin-audit-at = Quando
ton-admin-audit-who = Quem
ton-admin-audit-key = Configuração
ton-admin-audit-change = Mudança
ton-admin-audit-default = (padrão)
ton-admin-via-apply = config apply

## ilia fork: the debug booking page (CALRS_DEBUG_BOOKING, src/web/debug_booking.rs)

nav-admin-debug-booking = Reserva de teste
dbg-title = Reserva de teste
dbg-intro = Agende uma reunião de teste como um convidado faria, sem preencher o formulário do convidado toda vez. A reserva passa pelo mesmo caminho da página pública de agendamento: as verificações, o preço e a fatura em TON, a retenção do horário e os e-mails. O pagamento nunca é pulado nem marcado como recebido: pague a fatura pela sua carteira ou cancele a reserva.
dbg-switch-note = Desative esta página quando terminar a depuração, com o interruptor no topo da página:
dbg-cancelled = Reservas de teste canceladas: { $count }.
dbg-no-types = Você não tem nenhum tipo de evento pessoal ativado.
dbg-event-type = Tipo de evento
dbg-priced = pago
dbg-private-short = privado
dbg-choose = Mostrar
dbg-price = Preço
dbg-price-now-free = grátis agora (você aprova a solicitação)
dbg-price-now-ton = { $ton } TON agora
dbg-price-ladder = pela demanda, fixado na reserva
dbg-price-free-used = este convidado já teve uma reserva grátis recentemente, então vale o primeiro preço
dbg-free = grátis
dbg-private = Este tipo de evento não é público: para cada reserva de teste é criado um convite de uso único para o seu próprio endereço.
dbg-ton-off = Os pagamentos em TON estão desativados neste servidor, então um tipo de evento pago não pode ser reservado agora.
dbg-captcha-on = O captcha está ativado nos formulários de agendamento. Esta página não consegue resolvê-lo, então enquanto ele estiver ativo o caminho de reserva recusa as reservas de teste.
dbg-err-username = Sua conta não tem nome de usuário, então não tem páginas de agendamento.
dbg-slot = Horário
dbg-tz = Horários em { $tz }, o fuso horário do seu perfil.
dbg-no-slots = Nenhum horário livre nos próximos 31 dias.
dbg-name = Nome
dbg-email = E-mail
dbg-email-help = Somente os seus próprios endereços: o e-mail de login e o e-mail de agendamentos.
dbg-telegram-username = Usuário do Telegram
dbg-telegram-required = obrigatório para este tipo de evento
dbg-notes = Observações
dbg-notes-default = Reserva de teste da página de depuração.
dbg-own-chat = Telegram: entregar as mensagens para o convidado no meu próprio chat do Telegram vinculado
dbg-own-chat-off = O Telegram está desativado neste servidor (sem token do bot).
dbg-own-chat-linked = Seu chat vinculado: { $who }.
dbg-own-chat-help = O lado do convidado da reserva (o que pagar, a confirmação, o lembrete, um cancelamento) chega no chat em que o bot já escreve para você, como se você tivesse aberto ali o link do convidado. Desmarcado, a página de pagamento mostra o link do convidado como sempre.
dbg-own-chat-not-linked = Seu chat do Telegram não está vinculado. Vincule-o primeiro e depois volte aqui:
dbg-own-chat-no-username = sem nome de usuário
dbg-test-note = É uma reserva real, marcada como teste. Enquanto existir, ela retém o horário, conta para o preço pela demanda e envia os e-mails e mensagens de sempre para o seu próprio endereço. Cancele-a quando terminar.
dbg-submit = Reservar como convidado
dbg-list = Minhas reservas de teste
dbg-list-none = Ainda não há reservas de teste.
dbg-col-when = Quando
dbg-col-type = Tipo de evento
dbg-col-status = Status
dbg-col-payment = Pagamento
dbg-col-telegram = Telegram
dbg-open-pay = página de pagamento
dbg-own-chat-yes = meu chat
dbg-cancel-all = Cancelar todas as minhas reservas de teste ({ $count })
dbg-cancel-all-help = Cancela cada reserva de teste sua que ainda está de pé (uma pendente é recusada) do mesmo jeito que o painel de reservas: as faturas abertas são fechadas e os avisos de sempre são enviados. As outras reservas não são tocadas.
dbg-cancel-reason = Reserva de teste cancelada pela página de depuração.
dbg-impersonating = Pare de se passar por outro usuário para usar a página de reserva de teste.
dbg-err-type = Escolha um dos seus próprios tipos de evento.
dbg-err-email = Use um dos seus próprios endereços.
dbg-err-slot = Escolha um horário da lista.
dbg-err-own-chat = Vincule primeiro o seu chat do Telegram ou desmarque a caixa do Telegram.
dbg-own-chat-failed = A reserva de teste foi criada, mas as mensagens do convidado não puderam ser encaminhadas para o seu chat do Telegram: o chat foi desvinculado, o bot foi parado ou o link expirou nesse meio-tempo. A reserva continua valendo e ocupa o horário: abra a página de pagamento na lista abaixo ou cancele a reserva.
dbg-st-pending = pendente
dbg-st-confirmed = confirmada
dbg-st-cancelled = cancelada
dbg-st-declined = recusada
dbg-inv-open = aguardando pagamento
dbg-inv-paid = paga
dbg-inv-confirmed = paga e confirmada
dbg-inv-expired = expirada
dbg-inv-closed = fechada
dbg-inv-waived = confirmada sem pagamento
dbg-banner = DEPURAÇÃO · reserva de teste
dbg-badge-test = TESTE
ton-admin-debug-title = Depuração
ton-admin-debug-intro = Reserva de teste: agende seus próprios tipos de evento como um convidado faria (o preço real, a fatura, a página de pagamento e o Telegram), sem preencher o formulário do convidado. Só para administradores. Enquanto está desativada, a página responde 404 e nada leva a ela.
ton-admin-debug-state-on = Reserva de teste: ativada
ton-admin-debug-state-off = Reserva de teste: desativada
ton-admin-debug-turn-on = Ativar
ton-admin-debug-turn-off = Desativar
ton-admin-debug-open = Abrir a reserva de teste
ton-admin-debug-locked-env = Definido pelo ambiente do servidor ({ $var }={ $value }). Para mudar aqui, tire { $var } do ambiente e reinicie o calrs.
ton-admin-debug-locked-apply = Definido pelo config apply (site.ton.debug_booking). Mude no documento do config apply, ou tire a chave para passar a esta página.
ton-admin-debug-saved-on = A reserva de teste está ativada.
ton-admin-debug-saved-off = A reserva de teste está desativada.
ton-admin-debug-saved-locked = Nada mudou: o interruptor está bloqueado.
ton-admin-f-debug_booking = Reserva de teste
dbg-telegram-from-chat = Preenchido a partir do seu chat do Telegram vinculado.
dbg-telegram-from-setting = Preenchido a partir do bloco Debug de
dbg-telegram-none = Nada para preencher: defina um nome no bloco Debug de
dbg-timing = Prazos desta reserva de teste
dbg-timing-normal = Normais: as configurações do site (página “Pagamentos TON”)
dbg-timing-fast = Teste rápido: { $window } min para pagar; renovações: { $renewals }, de { $renew } min cada (o convidado é chamado a pagar de novo); depois a fatura expira e a reserva é cancelada automaticamente. Tolerância { $grace } min, margem { $margin } min.
dbg-timing-custom = Personalizados, em minutos (um campo vazio usa o valor rápido):
dbg-timing-window = Janela de pagamento, min
dbg-timing-renew-window = Janela renovada, min
dbg-timing-renewals = Renovações
dbg-timing-help = Só para a fatura desta reserva de teste; pode ser mais curta do que o site permite (pelo menos { $min } min). A janela ainda termina antes da antecedência mínima da reunião. Sem pagamento, a reserva é cancelada automaticamente: enquanto isso o vigia verifica mais ou menos a cada 10 segundos (com menos frequência só se o indexador TON limitar as requisições ou o recusar), e o calrs libera o horário em até um minuto depois que a fatura expira. O pagamento nunca é marcado como recebido.
dbg-err-timing = Escolha os prazos. Minutos personalizados: janela 2–240, janela renovada 2–1440, renovações 0–5.
dbg-col-timing = Prazos
dbg-timing-site = configurações do site
dbg-timing-summary = teste: { $window } min, renovações { $renewals } × { $renew } min
dbg-renewals = renovada { $n } de { $max }
dbg-cd-until = pagar até { $expires } (uma transferência conta até { $settle })
dbg-cd-pay = faltam { $time } para pagar
dbg-cd-grace = janela encerrada; uma transferência enviada nos próximos { $time } ainda conta
dbg-cd-wait = janela encerrada: renovada ou expirada no próximo passo do vigia
dbg-list-live = Enquanto uma reserva de teste estiver pendente, esta lista se atualiza sozinha a cada 10 segundos.
dbg-guest-lang = Idioma do convidado
dbg-guest-lang-help = O idioma das páginas, e-mails e mensagens do Telegram do convidado para esta reserva de teste. Por padrão, o idioma da sua interface. Os e-mails para os anfitriões continuam no idioma de cada anfitrião.
dbg-err-lang = Escolha um idioma do convidado na lista.
dbg-col-lang = Idioma
dbg-no-chat-title = Seu chat do Telegram não está vinculado
dbg-no-chat-body = “Entregar as mensagens para o convidado no meu próprio chat do Telegram vinculado” não está disponível até você vincular seu chat em Perfil e configurações → Telegram. Vincule lá e depois volte a esta página.
dbg-no-chat-link = Vincular meu chat do Telegram
ton-admin-debug-tg-label = Usuário do Telegram do convidado para reservas de teste
ton-admin-debug-tg-save = Salvar
ton-admin-debug-tg-help = Preenchido na página de reserva de teste quando o seu chat do Telegram vinculado não tem nome de usuário (para tipos de evento que pedem um). Sem @; vazio: nenhum.
ton-admin-debug-tg-locked-apply = Bloqueado pelo config apply (site.ton.debug_booking_telegram). Altere no documento do config apply ou omita a chave para entregá-lo a esta página.
ton-admin-debug-tg-saved = Usuário do Telegram do convidado salvo.
ton-admin-debug-tg-invalid = Nada foi salvo: não é um usuário do Telegram (uma letra latina, depois letras, dígitos e _, de 4 a 32 caracteres).
ton-admin-f-debug_booking_telegram = Reserva de teste: usuário do Telegram do convidado

## ilia fork: event type translations (src/web/event_texts.rs)
etf-translations = Traduções
etf-translations-help = Os convidados que leem as páginas de agendamento em um destes idiomas veem este título e esta descrição no lugar dos de cima, também nos e-mails e mensagens. Os demais idiomas mostram os de cima.
etf-translation-language = Idioma
etf-translation-description-help = Aceita **negrito**, *itálico* e [links](url). Se ficar vazia, este idioma não mostra descrição.
etf-translation-add = Adicionar um idioma
etf-translation-remove = Remover
form-error-translation-language = Escolha um idioma para cada tradução.
form-error-translation-duplicate = Cada idioma pode ter só uma tradução.
form-error-translation-title-required = Cada tradução precisa de um título.
form-error-translation-title-length = Um título traduzido deve ter no máximo 255 caracteres.

## ilia fork: 3CX video meetings (src/web/threecx.rs)
admin-threecx = Reuniões de vídeo 3CX
admin-threecx-help = Cada reserva confirmada de um tipo de evento cujo local é “Reunião 3CX” ganha sua própria reunião agendada neste PABX 3CX. Os convidados recebem o link da reunião; os anfitriões, o link do organizador na agenda e nos e-mails. Mover ou cancelar a reserva move ou exclui a reunião. O e-mail do convidado nunca é enviado ao 3CX, então o 3CX não escreve para o convidado.
admin-threecx-base-url = Endereço do PABX
admin-threecx-extension = Ramal do organizador
admin-threecx-extension-help = O ramal ao qual as reuniões pertencem, por exemplo 100.
admin-threecx-api-key = Chave da API de videoconferência
admin-threecx-api-key-help = A chave da API de videoconferência do 3CX, do console de administração do 3CX. Ela é guardada criptografada e nunca mais é mostrada.
admin-threecx-display-name-help = O que os convidados veem como local, por exemplo “3CX”. Vazio: “Videochamada”.
admin-threecx-save = Salvar configurações do 3CX
admin-threecx-test = Testar conexão
admin-threecx-clear = Remover configurações do 3CX
admin-threecx-notice-saved = Configurações do 3CX salvas.
admin-threecx-notice-cleared = Configurações do 3CX removidas, junto com a chave.
admin-threecx-notice-ok = O 3CX respondeu: o endereço e a chave funcionam.
admin-threecx-notice-auth = O 3CX recusou a chave. As chamadas ao 3CX ficam pausadas por uma hora para que o PABX não bloqueie este servidor; salvar uma nova chave ou testar de novo encerra a pausa.
admin-threecx-notice-transport = O 3CX não respondeu. Verifique o endereço e se este servidor consegue alcançá-lo.
admin-threecx-notice-service = O 3CX respondeu com um erro. Verifique se a videoconferência está ativada para o ramal.
admin-threecx-notice-bad-link = O 3CX devolveu um link de reunião em outro endereço. Verifique o endereço do PABX.
admin-threecx-notice-not-set = Informe primeiro o endereço, o ramal e a chave.
admin-threecx-notice-bad-base-url = Não salvo: o endereço deve começar com https:// e ter só o host, sem caminho.
admin-threecx-notice-bad-extension = Não salvo: o ramal deve ter de 1 a 10 dígitos.
admin-threecx-notice-bad-api-key = Não salvo: a chave deve ter de 16 a 256 caracteres sem espaços.
admin-threecx-notice-bad-display-name = Não salvo: o rótulo pode ter no máximo 100 caracteres.
admin-threecx-notice-bad-pair = Não salvo: o endereço e o ramal andam juntos, e uma chave precisa dos dois.
admin-threecx-notice-key-env = Não guardado: a chave é definida pela implantação (CALRS_THREECX_API_KEY). Altere-a lá.
admin-threecx-api-key-env = Definida pela implantação (CALRS_THREECX_API_KEY). Altere-a nos segredos da implantação e implante de novo.
admin-threecx-api-key-env-bad = CALRS_THREECX_API_KEY está definida mas não é uma chave (16 a 256 caracteres sem espaços): as reuniões 3CX estão desligadas até a implantação corrigir isso.
admin-threecx-api-key-env-placeholder = Definida pela implantação
etf-location-threecx = Reunião 3CX (criada para cada reserva)
etf-threecx-hint = Uma reunião 3CX é criada para cada reserva confirmada e acompanha suas mudanças e o cancelamento. Configure o 3CX na página de administração.

## ilia fork: profile translations (src/web/user_texts.rs)
settings-translations-help = Os convidados que leem suas páginas em um destes idiomas veem este nome, cargo e biografia no lugar dos de cima, também nos e-mails e mensagens. Um campo vazio mostra o de cima; os demais idiomas mostram os de cima.
settings-error-translation-name-length = Um nome traduzido deve ter no máximo 255 caracteres.

## ilia fork: where a booking came from (src/booking_source.rs), shown to hosts only
booking-source-label = Origem:
booking-source-widget = widget
booking-source-link = link
booking-source-direct = link direto
booking-source-debug = agendamento de teste
booking-source-unlisted = site fora da lista de incorporação
booking-source-hint = De onde o convidado agendou, segundo o navegador dele

## ilia fork: the guest's client (src/booking_client/), shown to hosts only
booking-client-label = Cliente:
booking-client-hint = Dispositivo e conexão do convidado: o que o servidor viu e o que o navegador informou
booking-client-geo-credit = Geolocalização de IP por DB-IP
booking-client-desktop = computador
booking-client-mobile = celular
booking-client-tablet = tablet
booking-client-bot = bot
booking-client-screen = tela { $size }
booking-client-device-tz = fuso horário do dispositivo { $tz }
booking-client-clock-ahead = relógio adiantado { $minutes } min
booking-client-clock-behind = relógio atrasado { $minutes } min
booking-client-touch = tela sensível ao toque
booking-client-scheme-light = tema claro
booking-client-scheme-dark = tema escuro
booking-client-ip = Endereço IP:
booking-client-location = Localização pelo IP:
booking-client-network = Rede:
booking-client-device = Dispositivo:
booking-client-user-agent = User-Agent:
booking-client-languages = Idiomas:
booking-client-timezone = Fuso horário do dispositivo:
booking-client-clock = Relógio do dispositivo:
