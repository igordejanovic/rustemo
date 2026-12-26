use rustemo::{rustemo_mod, Parser};
use rustemo_compiler::output_cmp;

use self::keyword::KeywordParser;

rustemo_mod!(keyword, "/src/regressions/issue_31_keyword_word_boundary");
rustemo_mod!(
    keyword_actions,
    "/src/regressions/issue_31_keyword_word_boundary"
);

#[test]
fn keyword_word_boundaries() {
    let result = KeywordParser::new()
        .parse(
            "fn_y = 0
fn test_fn():
    fn_x = 0
    int some_int = 1
    my_fn_end = 2
    int_x = 3
    end_x = 4
end",
        )
        .unwrap();
    output_cmp!(
        "src/regressions/issue_31_keyword_word_boundary/result.ast",
        format!("{result:#?}")
    );
}
