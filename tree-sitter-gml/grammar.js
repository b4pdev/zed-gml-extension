/**
 * Permissive GML (GameMaker Language) grammar for syntax highlighting.
 * Token-oriented: balanced brackets are parsed recursively and every token is
 * classified (keyword, constant, number, string, identifier, operator,
 * punctuation, comment, preprocessor). No semantic AST.
 */
module.exports = grammar({
  name: 'gml',

  extras: $ => [/\s+/, $.line_comment, $.block_comment],

  word: $ => $.identifier,

  rules: {
    source_file: $ => repeat($._item),

    _item: $ => choice(
      $.preprocessor,
      $.block,
      $.paren,
      $.bracket,
      $.keyword,
      $.boolean,
      $.constant,
      $.number,
      $.string,
      $.identifier,
      $.operator,
      $.punctuation
    ),

    block: $ => seq('{', repeat($._item), '}'),
    paren: $ => seq('(', repeat($._item), ')'),
    bracket: $ => seq('[', repeat($._item), ']'),

    keyword: $ => choice(
      'var', 'function', 'constructor', 'new', 'delete', 'static',
      'globalvar', 'enum', 'if', 'else', 'for', 'while', 'do', 'until',
      'repeat', 'switch', 'case', 'default', 'break', 'continue',
      'return', 'exit', 'with', 'try', 'catch', 'finally', 'throw',
      'and', 'or', 'not', 'xor', 'div', 'mod', 'begin', 'end'
    ),

    boolean: $ => choice('true', 'false'),

    constant: $ => choice(
      'undefined', 'noone', 'all', 'self', 'other', 'global', 'local',
      'pi', 'infinity', 'NaN'
    ),

    number: $ => token(choice(
      /0[xX][0-9A-Fa-f_]+/,
      /0[bB][01_]+/,
      /\$[0-9A-Fa-f]{3,8}/,
      /\d[\d_]*(\.[\d_]*)?([eE][+-]?\d+)?/,
      /\.\d[\d_]*([eE][+-]?\d+)?/
    )),

    string: $ => token(choice(
      /@"[^"]*"/,
      /@'[^']*'/,
      /"([^"\\\n]|\\.)*"/,
      /'([^'\\\n]|\\.)*'/
    )),

    identifier: $ => /[A-Za-z_][A-Za-z0-9_]*/,

    operator: $ => token(choice(
      '<<=', '>>=', '++', '--', '==', '!=', '<=', '>=', '&&', '||', '^^',
      '<<', '>>', '+=', '-=', '*=', '/=', '%=', '&=', '|=', '^=',
      '??', '?.', '=>',
      '+', '-', '*', '/', '%', '=', '<', '>', '!', '~', '&', '|', '^',
      '?', '@', '#', '$'
    )),

    punctuation: $ => token(choice(',', ';', ':', '.')),

    line_comment: $ => token(/\/\/[^\n]*/),

    block_comment: $ => token(/\/\*(?:[^*]|\*+[^*/])*\*+\//),

    preprocessor: $ => token(/#[A-Za-z_][A-Za-z0-9_]*[^\n]*/)
  }
});
