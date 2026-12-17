# tree-sitter-gml

Permissive Tree-sitter grammar for GML (GameMaker Language) used for syntax
highlighting in the Zed GML extension.

Token-oriented grammar: comments, strings (including raw `@""`), numbers
(decimal, hex, binary, ``), keywords, constants, operators,
punctuation, preprocessor lines and recursively balanced `{}`, `()`, `[]`.

## Build

    tree-sitter generate
    tree-sitter parse path/to/file.gml

## License

MIT
