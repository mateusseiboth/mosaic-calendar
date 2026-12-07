pragma Singleton
import QtQuick

// Nomes e contas de datas para as telas, em pt-BR. A semana começa no
// domingo. Datas trafegam com o Rust como "AAAA-MM-DD" e "AAAA-MM-DDTHH:MM",
// sempre em hora local.
QtObject {
    readonly property var weekdays: ["domingo", "segunda-feira", "terça-feira", "quarta-feira",
                                     "quinta-feira", "sexta-feira", "sábado"]
    readonly property var weekdaysShort: ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"]
    readonly property var weekdayInitials: ["d", "s", "t", "q", "q", "s", "s"]
    readonly property var months: ["janeiro", "fevereiro", "março", "abril", "maio", "junho", "julho",
                                   "agosto", "setembro", "outubro", "novembro", "dezembro"]
    readonly property var monthsShort: ["jan", "fev", "mar", "abr", "mai", "jun",
                                        "jul", "ago", "set", "out", "nov", "dez"]

    // Opções do editor. `minutes` -1 = nenhum lembrete.
    readonly property var durationChoices: [
        { label: "30 minutos", minutes: 30, allDay: false },
        { label: "1 hora", minutes: 60, allDay: false },
        { label: "1 hora e 30 minutos", minutes: 90, allDay: false },
        { label: "2 horas", minutes: 120, allDay: false },
        { label: "dia inteiro", minutes: 1440, allDay: true }
    ]
    readonly property var reminderChoices: [
        { label: "nenhum", minutes: -1 },
        { label: "5 minutos", minutes: 5 },
        { label: "15 minutos", minutes: 15 },
        { label: "30 minutos", minutes: 30 },
        { label: "1 hora", minutes: 60 },
        { label: "1 dia", minutes: 1440 }
    ]
    readonly property var repeatChoices: [
        { label: "uma vez", key: "" },
        { label: "todos os dias", key: "daily" },
        { label: "toda semana", key: "weekly" },
        { label: "todo mês", key: "monthly" },
        { label: "todo ano", key: "yearly" }
    ]

    function pad(n) { return n < 10 ? "0" + n : "" + n }

    // ---- Texto <-> Date

    function dayKey(d) { return d.getFullYear() + "-" + pad(d.getMonth() + 1) + "-" + pad(d.getDate()) }
    function dateTimeKey(d) { return dayKey(d) + "T" + pad(d.getHours()) + ":" + pad(d.getMinutes()) }

    // Lê "AAAA-MM-DD" ou "AAAA-MM-DDTHH:MM" como hora local (o Date do JS
    // leria a forma sem fuso de jeitos diferentes conforme o motor).
    function parse(text) {
        const m = /^(\d{4})-(\d{2})-(\d{2})(?:T(\d{2}):(\d{2}))?/.exec(text || "")
        if (!m) return new Date(NaN)
        return new Date(+m[1], +m[2] - 1, +m[3], +(m[4] || 0), +(m[5] || 0))
    }

    // ---- Contas

    function startOfDay(d) { return new Date(d.getFullYear(), d.getMonth(), d.getDate()) }
    function addDays(d, n) { return new Date(d.getFullYear(), d.getMonth(), d.getDate() + n) }
    function addMinutes(d, n) { return new Date(d.getTime() + n * 60000) }
    function daysInMonth(year, month0) { return new Date(year, month0 + 1, 0).getDate() }
    // Mesmo dia `n` meses depois, recuado para o último dia do mês se preciso.
    function addMonths(d, n) {
        const first = new Date(d.getFullYear(), d.getMonth() + n, 1)
        const last = daysInMonth(first.getFullYear(), first.getMonth())
        return new Date(first.getFullYear(), first.getMonth(), Math.min(d.getDate(), last))
    }
    function startOfWeek(d) { return addDays(d, -d.getDay()) }
    function isSameDay(a, b) { return dayKey(a) === dayKey(b) }

    // A ocorrência {start, end} toca o dia `day`?
    function occursOn(o, day) {
        const start = parse(o.start).getTime(), end = parse(o.end).getTime()
        const dayStart = startOfDay(day).getTime(), dayEnd = addDays(day, 1).getTime()
        return start < dayEnd && (end > dayStart || start >= dayStart)
    }

    // Início sugerido para um compromisso novo no dia `day`: a próxima hora
    // cheia, se for hoje; senão, 9h.
    function suggestedStart(day, now) {
        if (!isSameDay(day, now)) return new Date(day.getFullYear(), day.getMonth(), day.getDate(), 9, 0)
        return new Date(now.getFullYear(), now.getMonth(), now.getDate(), now.getHours() + 1, 0)
    }

    // ---- Textos

    function time(d) { return pad(d.getHours()) + ":" + pad(d.getMinutes()) }
    function shortDate(d) { return pad(d.getDate()) + "/" + pad(d.getMonth() + 1) + "/" + d.getFullYear() }
    // "segunda-feira, 7 de dezembro"
    function longDate(d) { return weekdays[d.getDay()] + ", " + d.getDate() + " de " + months[d.getMonth()] }
    // "segunda-feira, 7 de dezembro de 2026"
    function longDateWithYear(d) { return longDate(d) + " de " + d.getFullYear() }
    // Ano só quando não é o atual.
    function longDateNear(d, now) {
        return d.getFullYear() === now.getFullYear() ? longDate(d) : longDateWithYear(d)
    }
    // "dezembro de 2026"
    function monthYear(d) { return months[d.getMonth()] + " de " + d.getFullYear() }
    // "6 a 12 de dezembro", "29 de novembro a 5 de dezembro",
    // "28 de dezembro de 2026 a 3 de janeiro de 2027"
    function weekRange(first) {
        const last = addDays(first, 6)
        const tail = last.getDate() + " de " + months[last.getMonth()]
        if (first.getFullYear() !== last.getFullYear())
            return first.getDate() + " de " + months[first.getMonth()] + " de " + first.getFullYear()
                   + " a " + tail + " de " + last.getFullYear()
        if (first.getMonth() !== last.getMonth())
            return first.getDate() + " de " + months[first.getMonth()] + " a " + tail
        return first.getDate() + " a " + tail
    }

    function plural(n, one, many) { return n + " " + (n === 1 ? one : many) }

    // "30 minutos", "1 hora", "1 hora e 30 minutos", "dia inteiro", "3 dias"
    function durationLabel(minutes, allDay) {
        if (allDay) {
            const days = Math.max(1, Math.round(minutes / 1440))
            return days === 1 ? "dia inteiro" : plural(days, "dia", "dias")
        }
        const hours = Math.floor(minutes / 60), rest = minutes % 60
        if (hours === 0) return plural(rest, "minuto", "minutos")
        if (rest === 0) return plural(hours, "hora", "horas")
        return plural(hours, "hora", "horas") + " e " + plural(rest, "minuto", "minutos")
    }

    // "nenhum", "na hora", "15 minutos", "1 hora", "1 dia"
    function reminderLabel(minutes) {
        if (minutes < 0) return "nenhum"
        if (minutes === 0) return "na hora"
        if (minutes % 1440 === 0) return plural(minutes / 1440, "dia", "dias")
        if (minutes % 60 === 0) return plural(minutes / 60, "hora", "horas")
        return plural(minutes, "minuto", "minutos")
    }

    function repeatLabel(key) {
        const found = repeatChoices.find(c => c.key === (key || ""))
        return found ? found.label : "uma vez"
    }
}
