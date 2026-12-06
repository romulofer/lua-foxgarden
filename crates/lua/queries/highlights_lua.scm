; Lua highlights for FoxGarden, written for the editor's capture names.
;
; `tree-sitter-lua` bundles a query in nvim-treesitter's older vocabulary
; (`@repeat`, `@conditional`, `@field`, `@parameter`, `@method`), most of which
; the editor has no color for, so this one says the same things in the names it
; does know. Where one node matches several patterns the last one wins, so the
; general patterns come before the specific ones.

; Keywords
[
  "local"
  "global"
  "return"
  "goto"
  "in"
  "do"
  "end"
  "while"
  "repeat"
  "until"
  "if"
  "then"
  "elseif"
  "else"
  "for"
  "function"
  "and"
  "or"
  "not"
] @keyword

(break_statement) @keyword

(label_statement) @label

; Operators
(binary_expression
  operator: _ @operator)

(unary_expression
  operator: _ @operator)

"=" @operator

; Constants
(nil) @constant.builtin

[
  (false)
  (true)
] @constant.builtin

(vararg_expression) @constant

((identifier) @constant
  (#match? @constant "^[A-Z][A-Z_0-9]*$"))

((identifier) @variable.builtin
  (#eq? @variable.builtin "self"))

(number) @constant.numeric

; Tables
(field
  name: (identifier) @property)

(dot_index_expression
  field: (identifier) @property)

; Functions
(parameters
  (identifier) @variable.parameter)

(function_declaration
  name: [
    (identifier) @function
    (dot_index_expression
      field: (identifier) @function)
    (method_index_expression
      method: (identifier) @function.method)
  ])

(assignment_statement
  (variable_list
    .
    name: [
      (identifier) @function
      (dot_index_expression
        field: (identifier) @function)
    ])
  (expression_list
    .
    value: (function_definition)))

(table_constructor
  (field
    name: (identifier) @function
    value: (function_definition)))

(function_call
  name: [
    (identifier) @function.call
    (dot_index_expression
      field: (identifier) @function.call)
    (method_index_expression
      method: (identifier) @function.method.call)
  ])

(function_call
  name: (identifier) @function.builtin
  (#any-of? @function.builtin
    "assert" "collectgarbage" "dofile" "error" "getmetatable" "ipairs" "load" "loadfile"
    "next" "pairs" "pcall" "print" "rawequal" "rawget" "rawlen" "rawset" "require"
    "select" "setmetatable" "tonumber" "tostring" "type" "xpcall"))

; Literals and comments
(string) @string

(escape_sequence) @string.escape

(comment) @comment

; LuaDoc / LuaLS annotations: `---@param name string`.
((comment) @comment.doc
  (#match? @comment.doc "^---"))

(hash_bang_line) @comment
