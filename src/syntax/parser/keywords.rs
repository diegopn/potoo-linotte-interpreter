use super::*;

pub(crate) fn is_builtin(name: &str) -> bool {
    matches!(
        name,
        "hasard"
            | "carré"
            | "sin"
            | "asin"
            | "acos"
            | "cos"
            | "entier"
            | "décimal"
            | "arrondi"
            | "tan"
            | "atan"
            | "atan2"
            | "log"
            | "logn"
            | "abs"
            | "racine"
            | "cube"
            | "non"
            | "ascii"
            | "unicode"
            | "chr"
            | "ter"
            | "ternaire"
            | "clone"
            | "exp"
    )
}

pub(super) fn is_boundary(word: &str) -> bool {
    let word = word.to_lowercase();
    is_command(&word)
        || resource_verb(&word).is_some()
        || matches!(
            word.as_str(),
            "un" | "une"
                | "est"
                | "valant"
                | "vaut"
                | "prend"
                | "contenant"
                | "ex"
                | "de"
                | "à"
                | "suivant"
                | "dans"
                | "par"
                | "avec"
                | "depuis"
                | "vers"
                | "en"
                | "sur"
                | "si"
                | "sinon"
                | "xsinon"
                | "tant"
                | "pour"
                | "chaque"
                | "ferme"
                | "affiche"
                | "demande"
                | "retourne"
                | "reviens"
                | "termine"
                | "appelle"
                | "parcours"
                | "évoque"
                | "evoque"
                | "fais"
                | "interromps"
                | "essaie"
                | "crée"
                | "contient"
                | "hérite"
                | "propose"
                | "référence"
                | "seconde"
                | "secondes"
                | "milliseconde"
                | "millisecondes"
                | "et"
                | "ou"
                | "xou"
                | "puiss"
                | "puissance"
                | "mod"
                | "modulo"
                | "sup"
                | "inf"
                | "égal"
                | "diff"
                | "rg"
                | "rd"
                | "va"
                | "ne"
        )
}

pub(super) fn is_command(word: &str) -> bool {
    matches!(
        word,
        "vide"
            | "mélange"
            | "inverse"
            | "trie"
            | "copie"
            | "convertis"
            | "concatène"
            | "fusionne"
            | "mesure"
            | "ajoute"
            | "soustrais"
            | "multiplie"
            | "divise"
            | "ôte"
            | "ote"
            | "supprime"
            | "cherche"
            | "insère"
            | "extrais"
            | "modifie"
            | "incrémente"
            | "décrémente"
            | "évalue"
            | "evalue"
            | "provoque"
            | "annihile"
            | "recharge"
            | "attache"
            | "nomme"
    )
}

pub(super) fn resource_verb(word: &str) -> Option<Resource> {
    Some(match word {
        "projette" | "montre" | "efface" | "déplace" | "pique" | "rafraîchis" | "avance"
        | "recule" | "tourne" | "peins" => Resource::Graphics,
        "joue" => Resource::Media,
        "attends" | "temporise" => Resource::Clock,
        "photographie" => Resource::Files,
        "ouvre" | "ferme" | "charge" | "décharge" | "configure" | "stimule" | "explore" => {
            Resource::Plugin
        }
        "observe" | "questionne" | "débogue" => Resource::System,
        _ => return None,
    })
}
