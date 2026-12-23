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
        settings: "Settings",
        limit_hint: "Lower means less heat and slower work.",
        install: "Install HushWatt for your user account? It also starts with Windows; you can turn that off in its settings.",
        welcome: "HushWatt is installed and running. Its icon is next to the clock; if you don't see it, click the arrow there.",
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
            "The mode is set, but the speed limit couldn't be applied.",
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
        settings: "Ayarlar",
        limit_hint: "Düşük sınır daha az ısı, daha yavaş çalışma demek.",
        install: "HushWatt kullanıcı hesabına kurulsun mu? Windows ile birlikte de başlar; bunu ayarlarından kapatabilirsin.",
        welcome: "HushWatt kuruldu ve çalışıyor. Simgesi saatin yanında; görmüyorsan oradaki oka tıkla.",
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
            "Mod ayarlandı ama hız sınırı uygulanamadı.",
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
        settings: "Einstellungen",
        limit_hint: "Niedriger heißt weniger Wärme und langsameres Arbeiten.",
        install: "HushWatt für dein Benutzerkonto installieren? Es startet auch mit Windows; das kannst du in den Einstellungen abschalten.",
        welcome: "HushWatt ist installiert und läuft. Das Symbol ist neben der Uhr; falls nicht sichtbar, klicke dort auf den Pfeil.",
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
            "Der Modus ist gesetzt, die Taktgrenze aber nicht.",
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
        settings: "Ajustes",
        limit_hint: "Un límite más bajo da menos calor y va más lento.",
        install: "¿Instalar HushWatt para tu cuenta de usuario? También se inicia con Windows; puedes desactivarlo en los ajustes.",
        welcome: "HushWatt está instalado y en marcha. Su icono está junto al reloj; si no lo ves, haz clic en la flecha.",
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
            "El modo está activo, pero no se pudo aplicar el límite de velocidad.",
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
        settings: "Configurações",
        limit_hint: "Um limite menor gera menos calor e deixa tudo mais lento.",
        install: "Instalar o HushWatt para sua conta de usuário? Ele também inicia com o Windows; você pode desativar isso nas configurações.",
        welcome: "O HushWatt foi instalado e está em execução. O ícone fica ao lado do relógio; se não aparecer, clique na seta.",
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
            "O modo foi definido, mas o limite de velocidade não foi aplicado.",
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
        settings: "Paramètres",
        limit_hint: "Une limite plus basse chauffe moins et ralentit le travail.",
        install: "Installer HushWatt pour votre compte ? Il démarre aussi avec Windows ; vous pouvez le désactiver dans ses paramètres.",
        welcome: "HushWatt est installé et fonctionne. Son icône est près de l’horloge ; si vous ne la voyez pas, cliquez sur la flèche.",
        remove: "Supprimer HushWatt ? La limite de vitesse est levée. Votre mode d’alimentation Windows ne change pas.",
        removed: "HushWatt a été supprimé.",
        setup_failed: "L’opération n’a pas abouti. Fermez HushWatt et réessayez.",
        unsupported: "Cette version de Windows n’offre pas de modes d’alimentation distincts pour le secteur et la batterie. HushWatt nécessite un Windows 11 à jour.",
        stuck: "La limite de vitesse n’a pas pu être retirée et reste active. Relancez HushWatt pour la retirer.",
        notes: [
            "L’économie d’énergie est active. Votre choix s’appliquera à son arrêt.",
            "Le Mode Jeu a la main. Votre choix s’appliquera ensuite.",
            "Le mode de gestion actif n’est pas « Utilisation normale » ; le mode peut être sans effet.",
            "Windows utilise un autre mode en ce moment. Votre choix est enregistré.",
            "Le mode est défini, mais la limite de vitesse n’a pas pu être appliquée.",
            "Windows n’a pas accepté la modification. Réessayez.",
        ],
        decimal: ',',
    },
];

#[cfg(test)]
mod tests {
    use super::*;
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
