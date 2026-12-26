; Comments
(line_comment) @comment
((line_comment) @comment.doc
  (#match? @comment.doc "^///([^/]|$)"))
((line_comment) @comment.doc
  (#match? @comment.doc "^//!"))
(block_comment) @comment

; Attributes
(file_attribute) @attribute
(attribute) @attribute

; Keywords
[
  "if"
  "else"
  "for"
  "in"
  "match"
  "select"
  "return"
  "break"
  "continue"
  "defer"
  "panic"
  "recover"
  "try"
  "spawn"
  "fun"
  "struct"
  "enum"
  "trait"
  "def"
  "type"
  "import"
  "where"
  "dyn"
  "as"
  "unsafe"
  "fixed"
  "box"
  "asm"
  "pub"
  "internal"
  "let"
  "var"
  "const"
] @keyword

(self) @variable.special
(self_parameter) @variable.special

; Literals
(boolean_literal) @boolean
(integer_literal) @number
(float_literal) @number
(char_literal) @string
(byte_literal) @string
(string_literal) @string
(raw_string_literal) @string
(multiline_string_literal) @string
(byte_string_literal) @string
(escape_sequence) @string.escape

(string_interpolation
  "${" @punctuation.special
  "}" @punctuation.special)

(asm_placeholder
  "${" @punctuation.special
  "}" @punctuation.special)

; Types
(type_identifier) @type
((type_identifier) @type.builtin
  (#match? @type.builtin "^(I8|I16|I32|I64|I128|ISize|U8|U16|U32|U64|U128|USize|F16|F32|F64|Bool|Char|String|Unit|Self|BuildTarget|CVoid|CChar|CShort|CUShort|CInt|CUInt|CLong|CULong|CLongLong|CULongLong|CSize|CSSize|Ptr|CFunc|Array|List|Slice|Seq|Map|Set|Option|Result|StringBuilder|Task|Channel|Sender|Receiver|Mutex|Any|TypeInfo)$"))

; Declarations
(function_declaration
  name: (identifier) @function)

(def_body
  (function_declaration
    name: (identifier) @function.method))

(trait_body
  (function_declaration
    name: (identifier) @function.method))

(struct_declaration
  name: (type_identifier) @type)

(enum_declaration
  name: (type_identifier) @type)

(trait_declaration
  name: (type_identifier) @type)

(type_alias_declaration
  name: (type_identifier) @type)

(const_declaration
  name: (identifier) @constant)

(struct_field
  name: (identifier) @property)

(enum_variant
  name: (type_identifier) @constant)

(parameter
  name: (identifier) @variable.parameter)

(lambda_parameter
  name: (identifier) @variable.parameter)

; Labels
(labeled_for_statement
  label: (identifier) @label)

(break_statement
  label: (identifier) @label)

(continue_statement
  label: (identifier) @label)

; Calls & field access
(call_expression
  function: (identifier) @function)

(call_expression
  function: (field_expression
    field: (identifier) @function.method))

(trailing_call_expression
  function: (identifier) @function)

(trailing_call_expression
  function: (field_expression
    field: (identifier) @function.method))

(field_expression
  field: (identifier) @property)

(enum_shorthand
  variant: (identifier) @constant)

(variant_pattern
  variant: (identifier) @constant)

(field_initializer
  name: (identifier) @property)

(named_argument
  name: (identifier) @variable.parameter)

; Imports
(import_path (identifier) @namespace)
(import_declaration alias: (identifier) @namespace)

; Operators & punctuation
[
  "->"
  "=>"
  "<-"
  "=="
  "!="
  "<="
  ">="
  "&&"
  "||"
  "??"
  "+="
  "-="
  "*="
  "/="
  "%="
  "&="
  "|="
  "^="
  "<<="
  ">>="
  "<<"
  ">>"
  "..="
  ".."
  "?."
  "?["
  "+"
  "-"
  "*"
  "/"
  "%"
  "="
  "<"
  ">"
  "!"
  "&"
  "|"
  "^"
  "~"
  "?"
] @operator

[
  "("
  ")"
  "["
  "]"
  "{"
  "}"
  ".{"
] @punctuation.bracket

[
  ","
  ";"
  ":"
  "."
] @punctuation.delimiter
