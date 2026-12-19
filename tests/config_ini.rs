use g360_vdesktop::config::{default_hotkey, defaults, resolve};

#[test]
fn b1_valid_ini_overrides_one_hotkey_and_preserves_other_defaults() {
    let clean = resolve("[hotkeys]\nswitch_2 = alt+2\n");

    // La clave modificada vale el valor configurado.
    assert_eq!(clean.hotkeys.get("switch_2"), Some(&"alt+2".to_string()));

    // Las claves no modificadas valen su default REAL (no None): si el mapa
    // resuelto no las tuviera, el assert fallaria.
    for key in ["switch_1", "switch_3", "switch_4"] {
        let expected = default_hotkey(key).expect("la clave canonica tiene default");
        assert_eq!(
            clean.hotkeys.get(key),
            Some(&expected),
            "la clave {key} deberia conservar su default real"
        );
    }
    assert_eq!(default_hotkey("switch_1").as_deref(), Some("alt+1"));
}

#[test]
fn b2_empty_ini_resolves_exactly_to_defaults() {
    assert_eq!(resolve(""), defaults());
}

#[test]
fn b3_malformed_lines_are_ignored_without_panic() {
    let text = concat!(
        "[hotkeys]\n",
        "linea sin igual\n",
        "[seccion_desconocida]\n",
        "switch_2 = invalido\n",
        "switch_3 =\n",
    );

    let resolved = resolve(text);
    assert_eq!(resolved, defaults());
}

#[test]
fn b4_unknown_key_is_ignored_and_defaults_remain_intact() {
    let resolved = resolve("[hotkeys]\nfoo=bar\n");
    let defaults = defaults();

    // La clave inventada NO debe aparecer en el mapa resuelto.
    assert!(
        !resolved.hotkeys.contains_key("foo"),
        "la clave desconocida no deberia estar en el mapa resuelto"
    );

    // El numero de claves resueltas es el de los defaults: ni una de mas ni
    // una de menos.
    assert_eq!(resolved.hotkeys.len(), defaults.hotkeys.len());

    // Los defaults reales siguen intactos.
    for key in ["switch_1", "switch_2", "switch_3", "switch_4"] {
        let expected = default_hotkey(key).expect("la clave canonica tiene default");
        assert_eq!(
            resolved.hotkeys.get(key),
            Some(&expected),
            "la clave {key} deberia conservar su default real"
        );
    }
}

#[test]
fn b5_crlf_bom_spaces_and_comments_match_clean_ini() {
    let clean = resolve("[hotkeys]\nswitch_2 = alt+2\n");
    let decorated = resolve(concat!(
        "\u{feff}[hotkeys]\r\n",
        "; comentario con punto y coma\r\n",
        "# comentario con almohadilla\r\n",
        "switch_2   =   alt+2   \r\n",
    ));

    assert_eq!(decorated, clean);
}
