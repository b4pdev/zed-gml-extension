(keyword) @keyword
(boolean) @boolean
(constant) @constant.builtin
(number) @number
(string) @string

(line_comment) @comment
(block_comment) @comment

(preprocessor) @preproc

(operator) @operator
(punctuation) @punctuation.delimiter

[
  "{"
  "}"
  "("
  ")"
  "["
  "]"
] @punctuation.bracket

(identifier) @variable

((identifier) @function.call
 . (paren))
