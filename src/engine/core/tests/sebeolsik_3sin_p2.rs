#[macro_use]
mod shared;

define_layout_test!("sebeolsik-3sin-p2");

#[test]
fn simple() {
    test_input(&[(Key::normal(U), "ㄷ", ""), (Key::normal(Z), "듸", "")]);
}

#[test]
fn cu() {
    test_input(&[(Key::normal(O), "ㅊ", ""), (Key::normal(O), "추", "")]);
}

#[test]
fn double_jongseong() {
    test_input(&[(Key::normal(T), "ㅋ", ""), (Key::normal(T), "ㅋ", "ㅋ")]);
}

#[test]
fn compose_jongseong_ssang_giyeok() {
    // 신세벌식 P2: 쌍기역 받침은 ㄱ 받침(C 키)을 두 번 눌러 입력한다.
    test_input(&[
        (Key::normal(J), "ㅇ", ""),
        (Key::normal(F), "아", ""),
        (Key::normal(C), "악", ""),
        (Key::normal(C), "앆", ""),
    ]);
}

#[test]
fn hello() {
    test_input(&[
        (Key::normal(J), "ㅇ", ""),
        (Key::normal(F), "아", ""),
        (Key::normal(S), "안", ""),
        (Key::normal(H), "ㄴ", "안"),
        (Key::normal(T), "녀", ""),
        (Key::normal(A), "녕", ""),
        (Key::normal(M), "ㅎ", "녕"),
        (Key::normal(F), "하", ""),
        (Key::normal(N), "ㅅ", "하"),
        (Key::normal(C), "세", ""),
        (Key::normal(J), "ㅇ", "세"),
        (Key::normal(X), "요", ""),
    ]);
}

#[test]
fn compose_jungseong() {
    test_input(&[
        (Key::normal(J), "ㅇ", ""),
        (Key::normal(O), "우", ""),
        (Key::normal(C), "웨", ""),
        (Key::normal(S), "웬", ""),
        (Key::normal(J), "ㅇ", "웬"),
        (Key::normal(Slash), "오", ""),
        (Key::normal(D), "외", ""),
    ]);
}

#[test]
fn dont_compose_jungseong() {
    test_input(&[
        (Key::normal(J), "ㅇ", ""),
        (Key::normal(B), "우", ""),
        (Key::normal(B), "웇", ""),
        (Key::normal(J), "ㅇ", "웇"),
        (Key::normal(V), "오", ""),
        (Key::normal(D), "옿", ""),
    ]);
}

#[test]
fn chocolate() {
    test_input(&[
        (Key::normal(J), "ㅇ", ""),
        (Key::normal(O), "우", ""),
        (Key::normal(C), "웨", ""),
        (Key::normal(S), "웬", ""),
        (Key::normal(O), "ㅊ", "웬"),
        (Key::normal(V), "초", ""),
        (Key::normal(Slash), "ㅋ", "초"),
        (Key::normal(V), "코", ""),
        (Key::normal(W), "콜", ""),
        (Key::normal(Y), "ㄹ", "콜"),
        (Key::normal(D), "리", ""),
        (Key::normal(Q), "릿", ""),
    ]);
}

// 초성체(받침 글쇠만 친 낱자): 기본은 날개셋 '신세벌식 P2.ist'처럼 겹받침으로 조합한다.
#[test]
fn isolated_jongseong_default_composes() {
    test_input(&[(Key::normal(C), "ㄱ", ""), (Key::normal(Q), "ㄳ", "")]);
    test_input(&[(Key::normal(C), "ㄱ", ""), (Key::shift(Q), "ㅒ", "ㄱ")]);
}

// ShiftComposeIsolatedJongseong: 날개셋 '신세벌식 P2 + 기호 확장'처럼 윗글쇠로만 조합한다.
fn shift_compose_addons() -> EnumSet<Addon> {
    Addon::ComposeJongseongSsang | Addon::ShiftComposeIsolatedJongseong
}

#[test]
fn shift_compose_isolated_jongseong() {
    let t = |keys: &[(Key, &str, &str)]| test_input_with_addon(keys, shift_compose_addons());

    // plain keys don't compose
    t(&[(Key::normal(C), "ㄱ", ""), (Key::normal(Q), "ㅅ", "ㄱ")]);
    t(&[(Key::normal(C), "ㄱ", ""), (Key::normal(C), "ㄱ", "ㄱ")]);
    t(&[(Key::normal(Q), "ㅅ", ""), (Key::normal(Q), "ㅅ", "ㅅ")]);
    t(&[(Key::normal(W), "ㄹ", ""), (Key::normal(C), "ㄱ", "ㄹ")]);
    // Shift composes the jongseong of the same key without Shift
    t(&[(Key::normal(C), "ㄱ", ""), (Key::shift(Q), "ㄳ", "")]);
    t(&[(Key::normal(Q), "ㅅ", ""), (Key::shift(Q), "ㅆ", "")]);
    t(&[(Key::normal(W), "ㄹ", ""), (Key::shift(C), "ㄺ", "")]);
    t(&[(Key::normal(S), "ㄴ", ""), (Key::shift(D), "ㄶ", "")]);
    // ... and the next plain key starts a new letter
    t(&[
        (Key::normal(C), "ㄱ", ""),
        (Key::shift(C), "ㄲ", ""),
        (Key::normal(Q), "ㅅ", "ㄲ"),
    ]);
    // ㄸ · ㅃ · ㅉ have no jongseong form: committed at once (ㄸ + ㅏ ≠ 따)
    t(&[
        (Key::normal(G), "ㄷ", ""),
        (Key::shift(G), "", "ㄸ"),
        (Key::normal(F), "ㅍ", ""),
    ]);
    t(&[(Key::normal(E), "ㅂ", ""), (Key::shift(E), "", "ㅃ")]);
    t(&[(Key::normal(V), "ㅈ", ""), (Key::shift(V), "", "ㅉ")]);
    // no composition: Shift keeps its own value
    t(&[(Key::normal(C), "ㄱ", ""), (Key::shift(W), "ㅑ", "ㄱ")]);
    t(&[
        (Key::normal(C), "ㄱ", ""),
        (Key::shift(Q), "ㄳ", ""),
        (Key::shift(Q), "ㅒ", "ㄳ"),
    ]);
    t(&[
        (Key::normal(C), "ㄱ", ""),
        (Key::shift(Q), "ㄳ", ""),
        (Key::normal(Backspace), "ㄱ", ""),
    ]);
    // jongseong inside a syllable compose as before
    t(&[
        (Key::normal(J), "ㅇ", ""),
        (Key::normal(F), "아", ""),
        (Key::normal(C), "악", ""),
        (Key::normal(C), "앆", ""),
    ]);
    t(&[
        (Key::normal(J), "ㅇ", ""),
        (Key::normal(F), "아", ""),
        (Key::normal(C), "악", ""),
        (Key::normal(Q), "앇", ""),
    ]);
    t(&[
        (Key::normal(J), "ㅇ", ""),
        (Key::normal(F), "아", ""),
        (Key::normal(C), "악", ""),
        (Key::shift(Q), "ㅒ", "악"),
    ]);
}

#[test]
fn shift_compose_isolated_ssang_word_commit() {
    // with word_commit the committed ㄸ goes to the word, not to the client
    let mut config = default_config();
    config.hangul.word_commit = true;
    config
        .hangul
        .addons
        .insert("sebeolsik-3sin-p2".into(), shift_compose_addons());
    test_input_impl(
        config,
        InputCategory::Hangul,
        &[
            (Key::normal(G), "ㄷ", ""),
            (Key::shift(G), "ㄸ", ""),
            (Key::normal(F), "ㄸㅍ", ""),
        ],
    );
}
