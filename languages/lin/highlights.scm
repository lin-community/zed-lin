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
] @keyword.control

[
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
] @keyword

[
  "pub"
  "internal"
  "let"
  "var"
  "const"
] @keyword.modifier

(self) @variable.builtin
(self_parameter) @variable.builtin

; Literals
(boolean_literal) @constant.builtin
(integer_literal) @number
(float_literal) @number.float
(char_literal) @character
(byte_literal) @character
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

(struct_declaration
  name: (type_identifier) @type.definition)

(enum_declaration
  name: (type_identifier) @type.definition)

(trait_declaration
  name: (type_identifier) @type.definition)

(type_alias_declaration
  name: (type_identifier) @type.definition)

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

(arrow_lambda_expression
  parameter: (identifier) @variable.parameter)

; Calls & field access
(call_expression
  function: (identifier) @function.call)

(call_expression
  function: (field_expression
    field: (identifier) @function.method.call))

(trailing_call_expression
  function: (identifier) @function.call)

(trailing_call_expression
  function: (field_expression
    field: (identifier) @function.method.call))

(field_expression
  field: (identifier) @property)

(enum_shorthand
  variant: (identifier) @constant)

(field_initializer
  name: (identifier) @property)

; Imports
(import_path (identifier) @module)
(import_declaration alias: (identifier) @module)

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
] @punctuation.bracket

[
  ","
  ";"
  ":"
  "."
] @punctuation.delimiter
