use as_maybe_static::AsStatic;

#[test]
fn example() {
    #[derive(Debug, PartialEq, Eq)]
    struct Voice;

    #[derive(Debug, PartialEq, Eq, AsStatic)]
    enum Deity {
        Yuya,
        SomeVoiceInHerHead(Voice),
    }

    assert_eq!(Deity::Yuya.as_static(), Some(&Deity::Yuya));
    assert_eq!(Deity::SomeVoiceInHerHead(Voice).as_static(), None);
}
