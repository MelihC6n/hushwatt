//! Interface text. English and Turkish are written by hand; de, es, pt-BR and fr still
//! need a native speaker's review.
use crate::{engine::Mode, status::Note};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lang {
    En,
    Tr,
    De,
    Es,
    Pt,
    Fr,
}

pub struct Text {
    pub name: &'static str,
    pub modes: [&'static str; 3],
    pub ac: &'static str,
    pub dc: &'static str,
    pub now: &'static str,
    pub run: &'static str,
    pub osd: &'static str,
    pub lang: &'static str,
    /// `{}` is a speed such as 3.4.
    pub upto: &'static str,
    pub limit: &'static str,
    pub off: &'static str,
    pub no_limit_hybrid: &'static str,
    pub hotkey: &'static str,
    pub exit: &'static str,
    pub other: &'static str,
    pub key_taken: &'static str,
    pub unsaved: &'static str,
    pub quiet_cost: &'static str,
    pub unlimited: &'static str,
    pub update: &'static str,
    pub older: &'static str,
    pub updates: &'static str,
    pub settings: &'static str,
    pub limit_hint: &'static str,
    pub install: &'static str,
    /// Shown once in the window after an install or update.
    pub welcome: &'static str,
    pub remove: &'static str,
    pub removed: &'static str,
    pub setup_failed: &'static str,
    pub unsupported: &'static str,
    /// Shown on exit when the speed limit could not be removed.
    pub stuck: &'static str,
    /// In the order of `Note`.
    pub notes: [&'static str; 6],
    pub decimal: char,
}

impl Lang {
    pub const ALL: [Lang; 6] = [Lang::En, Lang::Tr, Lang::De, Lang::Es, Lang::Pt, Lang::Fr];
    pub fn code(self) -> &'static str {
        ["en", "tr", "de", "es", "pt-BR", "fr"][self as usize]
    }
    pub fn from_code(c: &str) -> Option<Lang> {
        Lang::ALL.into_iter().find(|l| l.code() == c)
    }
    /// From a Windows LANGID; its low 10 bits are the primary language.
    pub fn from_langid(id: u16) -> Lang {
        match id & 0x3ff {
            0x1f => Lang::Tr,
            0x07 => Lang::De,
            0x0a => Lang::Es,
            0x16 => Lang::Pt,
            0x0c => Lang::Fr,
            _ => Lang::En,
        }
    }
    pub fn t(self) -> &'static Text {
        &TEXTS[self as usize]
    }
}

impl Text {
    pub fn mode(&self, m: Option<Mode>) -> &'static str {
        m.map_or(self.other, |m| self.modes[m as usize])
    }
    pub fn note(&self, n: Note) -> &'static str {
        self.notes[n as usize]
    }
    pub fn ghz(&self, mhz: u32) -> String {
        format!("{}{}{}", mhz / 1000, self.decimal, mhz % 1000 / 100)
    }
    pub fn up_to(&self, mhz: u32) -> String {
        self.upto.replace("{}", &self.ghz(mhz))
    }
}

static TEXTS: [Text; 6] = [
    Text {
        name: "English",
        modes: ["Performance", "Balanced", "Quiet"],
        ac: "Plugged in", dc: "On battery", now: "now",
        run: "Start with Windows", osd: "Show mode changes on screen", lang: "Language",
        upto: "up to {} GHz", limit: "Quiet speed limit", off: "No limit",
        no_limit_hybrid: "Not available on this processor yet",
        hotkey: "Shortcut", exit: "Exit", other: "Other mode",
        key_taken: "used by another app",
        unsaved: "The settings couldn't be saved.",
        quiet_cost: "Quiet lowers the processor's top speed: less heat, but heavy work takes longer.",
        unlimited: "The speed limit isn't available on this processor yet, so Quiet only sets the Windows mode.",
        update: "Update HushWatt to {}? Your settings stay.",
        older: "A newer HushWatt ({}) is installed. Replace it with this older version?",
        updates: "Look for a newer version",
        settings: "Settings",
        limit_hint: "Lower means less heat and slower work. It doesn't slow the graphics card.",
        install: "Install HushWatt for your user account? It also starts with Windows; you can turn that off in its settings.",
        welcome: "HushWatt is installed and running. Its icon is next to the clock; if you don't see it, click the arrow there. Drag it onto the taskbar to keep it visible.",
        remove: "Remove HushWatt? The Quiet speed limit is lifted. Your Windows power mode stays as it is.",
        removed: "HushWatt was removed.",
        setup_failed: "That didn't work. Close HushWatt and try again.",
        unsupported: "This Windows version doesn't offer separate power modes for AC and battery. HushWatt needs a current Windows 11.",
        stuck: "The Quiet speed limit couldn't be removed and is still active. Start HushWatt again to remove it.",
        notes: [
            "Energy saver is on. Your choice is saved and applies when it turns off.",
            "Game Mode is in control right now. Your choice applies afterwards.",
            "The active power plan isn't Balanced, so the mode may have no effect.",
            "Windows is running a different mode right now. Your choice is saved.",
            "The mode is set, but the speed limit couldn't be changed.",
            "Windows didn't accept the change. Try again.",
        ],
        decimal: '.',
    },
    Text {
        name: "Türkçe",
        modes: ["Performans", "Dengeli", "Sessiz"],
        ac: "Prizde", dc: "Bataryada", now: "şu an",
        run: "Windows ile başlat", osd: "Mod değişince ekranda göster", lang: "Dil",
        upto: "en çok {} GHz", limit: "Sessiz mod hız sınırı", off: "Sınır yok",
        no_limit_hybrid: "Bu işlemcide henüz kullanılamıyor",
        hotkey: "Kısayol", exit: "Çıkış", other: "Başka mod",
        key_taken: "başka bir uygulama kullanıyor",
        unsaved: "Ayarlar kaydedilemedi.",
        quiet_cost: "Sessiz mod işlemcinin en yüksek hızını düşürür: daha az ısı, ama ağır işler daha uzun sürer.",
        unlimited: "Hız sınırı bu işlemcide henüz kullanılamıyor; Sessiz yalnız Windows modunu ayarlıyor.",
        update: "HushWatt {} sürümüne güncellensin mi? Ayarların kalır.",
        older: "Daha yeni bir HushWatt ({}) kurulu. Bu eski sürümle değiştirilsin mi?",
        updates: "Yeni sürüme bak",
        settings: "Ayarlar",
        limit_hint: "Düşük sınır daha az ısı, daha yavaş çalışma demek. Ekran kartını yavaşlatmaz.",
        install: "HushWatt kullanıcı hesabına kurulsun mu? Windows ile birlikte de başlar; bunu ayarlarından kapatabilirsin.",
        welcome: "HushWatt kuruldu ve çalışıyor. Simgesi saatin yanında; görmüyorsan oradaki oka tıkla. Hep görünmesi için görev çubuğuna sürükle.",
        remove: "HushWatt kaldırılsın mı? Sessiz modun hız sınırı da kalkar. Windows güç modun olduğu gibi kalır.",
        removed: "HushWatt kaldırıldı.",
        setup_failed: "İşlem tamamlanamadı. HushWatt'ı kapatıp yeniden dene.",
        unsupported: "Bu Windows sürümünde priz ve batarya için ayrı güç modu yok. HushWatt için güncel bir Windows 11 gerekiyor.",
        stuck: "Sessiz modun hız sınırı kaldırılamadı ve hâlâ etkin. Kaldırmak için HushWatt'ı yeniden başlat.",
        notes: [
            "Enerji tasarrufu açık. Seçimin kayıtlı, kapanınca uygulanacak.",
            "Şu an Oyun Modu geçerli. Seçimin ondan sonra uygulanacak.",
            "Etkin güç planı Dengeli değil, mod etkisiz kalabilir.",
            "Windows şu an başka bir mod uyguluyor. Seçimin kayıtlı.",
            "Mod ayarlandı ama hız sınırı değiştirilemedi.",
            "Windows değişikliği kabul etmedi. Yeniden dene.",
        ],
        decimal: ',',
    },
    Text {
        name: "Deutsch",
        modes: ["Leistung", "Ausgewogen", "Leise"],
        ac: "Netzbetrieb", dc: "Akkubetrieb", now: "jetzt",
        run: "Mit Windows starten", osd: "Moduswechsel einblenden", lang: "Sprache",
        upto: "bis {} GHz", limit: "Taktgrenze im leisen Modus", off: "Keine",
        no_limit_hybrid: "Für diesen Prozessor noch nicht verfügbar",
        hotkey: "Tastenkürzel", exit: "Beenden", other: "Anderer Modus",
        key_taken: "von anderer App belegt",
        unsaved: "Die Einstellungen konnten nicht gespeichert werden.",
        quiet_cost: "Leise senkt den Höchsttakt des Prozessors: weniger Wärme, aber aufwendige Aufgaben dauern länger.",
        unlimited: "Die Taktgrenze ist für diesen Prozessor noch nicht verfügbar. Leise stellt nur den Windows-Modus um.",
        update: "HushWatt auf {} aktualisieren? Deine Einstellungen bleiben.",
        older: "Eine neuere Version ({}) ist installiert. Durch diese ältere ersetzen?",
        updates: "Nach neuer Version sehen",
        settings: "Einstellungen",
        limit_hint: "Niedriger heißt weniger Wärme und langsameres Arbeiten. Die Grafikkarte wird nicht gebremst.",
        install: "HushWatt für dein Benutzerkonto installieren? Es startet auch mit Windows; das kannst du in den Einstellungen abschalten.",
        welcome: "HushWatt ist installiert und läuft. Das Symbol ist neben der Uhr; falls nicht sichtbar, klicke dort auf den Pfeil. Zieh es auf die Taskleiste, damit es sichtbar bleibt.",
        remove: "HushWatt entfernen? Die Taktgrenze wird aufgehoben. Dein Windows-Energiemodus bleibt unverändert.",
        removed: "HushWatt wurde entfernt.",
        setup_failed: "Das hat nicht geklappt. Beende HushWatt und versuche es erneut.",
        unsupported: "Diese Windows-Version bietet keine getrennten Energiemodi für Netz- und Akkubetrieb. HushWatt benötigt ein aktuelles Windows 11.",
        stuck: "Die Taktgrenze konnte nicht entfernt werden und ist noch aktiv. Starte HushWatt erneut, um sie zu entfernen.",
        notes: [
            "Der Energiesparmodus ist an. Deine Auswahl gilt, sobald er aus ist.",
            "Gerade steuert der Spielmodus. Deine Auswahl gilt danach.",
            "Der aktive Energiesparplan ist nicht „Ausbalanciert“. Der Modus wirkt evtl. nicht.",
            "Windows nutzt gerade einen anderen Modus. Deine Auswahl ist gespeichert.",
            "Der Modus ist gesetzt, die Taktgrenze ließ sich aber nicht ändern.",
            "Windows hat die Änderung nicht übernommen. Versuche es erneut.",
        ],
        decimal: ',',
    },
    Text {
        name: "Español",
        modes: ["Rendimiento", "Equilibrado", "Silencioso"],
        ac: "Con corriente", dc: "Con batería", now: "ahora",
        run: "Iniciar con Windows", osd: "Mostrar los cambios en pantalla", lang: "Idioma",
        upto: "hasta {} GHz", limit: "Límite de velocidad en modo silencioso", off: "Sin límite",
        no_limit_hybrid: "Aún no disponible en este procesador",
        hotkey: "Atajo", exit: "Salir", other: "Otro modo",
        key_taken: "en uso por otra app",
        unsaved: "No se pudieron guardar los ajustes.",
        quiet_cost: "Silencioso baja la velocidad máxima del procesador: menos calor, pero los trabajos pesados tardan más.",
        unlimited: "El límite de velocidad aún no está disponible en este procesador; Silencioso solo cambia el modo de Windows.",
        update: "¿Actualizar HushWatt a la versión {}? Tus ajustes se conservan.",
        older: "Hay una versión más nueva ({}) instalada. ¿Sustituirla por esta más antigua?",
        updates: "Buscar una versión nueva",
        settings: "Ajustes",
        limit_hint: "Un límite más bajo da menos calor y va más lento. No frena la tarjeta gráfica.",
        install: "¿Instalar HushWatt para tu cuenta de usuario? También se inicia con Windows; puedes desactivarlo en los ajustes.",
        welcome: "HushWatt está instalado y en marcha. Su icono está junto al reloj; si no lo ves, haz clic en la flecha. Arrástralo a la barra de tareas para que quede visible.",
        remove: "¿Quitar HushWatt? Se elimina el límite de velocidad. Tu modo de energía de Windows no cambia.",
        removed: "HushWatt se ha quitado.",
        setup_failed: "No se pudo completar. Cierra HushWatt e inténtalo de nuevo.",
        unsupported: "Esta versión de Windows no ofrece modos de energía separados para corriente y batería. HushWatt necesita un Windows 11 actualizado.",
        stuck: "No se pudo quitar el límite de velocidad y sigue activo. Vuelve a abrir HushWatt para quitarlo.",
        notes: [
            "El ahorro de energía está activo. Tu elección se aplicará al desactivarlo.",
            "Ahora manda el Modo de juego. Tu elección se aplicará después.",
            "El plan de energía activo no es Equilibrado; el modo puede no tener efecto.",
            "Windows usa otro modo en este momento. Tu elección está guardada.",
            "El modo está activo, pero no se pudo cambiar el límite de velocidad.",
            "Windows no aceptó el cambio. Inténtalo de nuevo.",
        ],
        decimal: ',',
    },
    Text {
        name: "Português (Brasil)",
        modes: ["Desempenho", "Equilibrado", "Silencioso"],
        ac: "Na tomada", dc: "Na bateria", now: "agora",
        run: "Iniciar com o Windows", osd: "Mostrar mudanças na tela", lang: "Idioma",
        upto: "até {} GHz", limit: "Limite de velocidade no modo silencioso", off: "Sem limite",
        no_limit_hybrid: "Ainda não disponível neste processador",
        hotkey: "Atalho", exit: "Sair", other: "Outro modo",
        key_taken: "em uso por outro app",
        unsaved: "Não foi possível salvar as configurações.",
        quiet_cost: "O Silencioso reduz a velocidade máxima do processador: menos calor, mas tarefas pesadas demoram mais.",
        unlimited: "O limite de velocidade ainda não está disponível neste processador; o Silencioso só muda o modo do Windows.",
        update: "Atualizar o HushWatt para {}? Suas configurações são mantidas.",
        older: "Uma versão mais nova ({}) está instalada. Substituir por esta mais antiga?",
        updates: "Procurar versão nova",
        settings: "Configurações",
        limit_hint: "Um limite menor gera menos calor e deixa tudo mais lento. Não afeta a placa de vídeo.",
        install: "Instalar o HushWatt para sua conta de usuário? Ele também inicia com o Windows; você pode desativar isso nas configurações.",
        welcome: "O HushWatt foi instalado e está em execução. O ícone fica ao lado do relógio; se não aparecer, clique na seta. Arraste-o para a barra de tarefas para mantê-lo visível.",
        remove: "Remover o HushWatt? O limite de velocidade é retirado. Seu modo de energia do Windows não muda.",
        removed: "O HushWatt foi removido.",
        setup_failed: "Não foi possível concluir. Feche o HushWatt e tente de novo.",
        unsupported: "Esta versão do Windows não oferece modos de energia separados para tomada e bateria. O HushWatt precisa de um Windows 11 atualizado.",
        stuck: "O limite de velocidade não pôde ser removido e continua ativo. Abra o HushWatt novamente para removê-lo.",
        notes: [
            "A economia de energia está ativa. Sua escolha valerá quando ela for desativada.",
            "O Modo de Jogo está no controle agora. Sua escolha valerá depois.",
            "O plano de energia ativo não é o Equilibrado; o modo pode não ter efeito.",
            "O Windows está usando outro modo agora. Sua escolha está salva.",
            "O modo foi definido, mas não foi possível mudar o limite de velocidade.",
            "O Windows não aceitou a mudança. Tente de novo.",
        ],
        decimal: ',',
    },
    Text {
        name: "Français",
        modes: ["Performance", "Équilibré", "Silencieux"],
        ac: "Sur secteur", dc: "Sur batterie", now: "actuel",
        run: "Démarrer avec Windows", osd: "Afficher les changements à l’écran", lang: "Langue",
        upto: "jusqu’à {} GHz", limit: "Limite de vitesse en mode silencieux", off: "Aucune",
        no_limit_hybrid: "Pas encore disponible sur ce processeur",
        hotkey: "Raccourci", exit: "Quitter", other: "Autre mode",
        key_taken: "utilisé par une autre app",
        unsaved: "Les réglages n’ont pas pu être enregistrés.",
        quiet_cost: "Silencieux abaisse la vitesse maximale du processeur : moins de chaleur, mais les gros travaux prennent plus de temps.",
        unlimited: "La limite de vitesse n’est pas encore disponible sur ce processeur ; Silencieux ne change que le mode Windows.",
        update: "Mettre HushWatt à jour vers {} ? Vos réglages sont conservés.",
        older: "Une version plus récente ({}) est installée. La remplacer par celle-ci, plus ancienne ?",
        updates: "Chercher une version plus récente",
        settings: "Paramètres",
        limit_hint: "Plus la limite est basse, moins le PC chauffe, mais plus il est lent. Elle ne ralentit pas la carte graphique.",
        install: "Installer HushWatt pour votre compte ? Il démarre aussi avec Windows ; vous pouvez le désactiver dans ses paramètres.",
        welcome: "HushWatt est installé et fonctionne. Son icône est près de l’horloge ; si vous ne la voyez pas, cliquez sur la flèche. Faites-la glisser sur la barre des tâches pour la garder visible.",
        remove: "Supprimer HushWatt ? La limite de vitesse est levée. Votre mode d’alimentation Windows ne change pas.",
        removed: "HushWatt a été supprimé.",
        setup_failed: "L’opération n’a pas abouti. Fermez HushWatt et réessayez.",
        unsupported: "Cette version de Windows n’offre pas de modes d’alimentation distincts pour le secteur et la batterie. HushWatt nécessite un Windows 11 à jour.",
        stuck: "La limite de vitesse n’a pas pu être retirée et reste active. Relancez HushWatt pour la retirer.",
        notes: [
            "L’économiseur d’énergie est activé. Votre choix s’appliquera quand il sera désactivé.",
            "Le Mode Jeu a la main. Votre choix s’appliquera ensuite.",
            "Le mode de gestion d’alimentation n’est pas « Utilisation normale » ; votre choix peut rester sans effet.",
            "Windows utilise un autre mode en ce moment. Votre choix est enregistré.",
            "Le mode est défini, mais la limite de vitesse n’a pas pu être modifiée.",
            "Windows n’a pas accepté la modification. Réessayez.",
        ],
        decimal: ',',
    },
];

#[cfg(test)]
mod tests {
    use super::*;
    /// The tray tooltip holds 127 characters and cuts the rest without a sign.
    #[test]
    fn notes_fit_the_tooltip() {
        for l in Lang::ALL {
            for m in l.t().modes {
                for n in l.t().notes {
                    let tip = format!("HushWatt: {m}\n{n}");
                    assert!(tip.encode_utf16().count() <= 127, "{l:?}: {tip}");
                }
            }
        }
    }
    #[test]
    fn every_language_is_complete() {
        for l in Lang::ALL {
            let t = l.t();
            assert!(t.upto.contains("{}"));
            assert!(t.notes.iter().chain(&t.modes).all(|s| !s.is_empty()));
            assert_eq!(Lang::from_code(l.code()), Some(l));
        }
        assert_eq!(Lang::Tr.t().up_to(3400), "en çok 3,4 GHz");
        assert_eq!(Lang::from_langid(0x041f), Lang::Tr);
        assert_eq!(Lang::from_langid(0x0411), Lang::En);
    }
}
