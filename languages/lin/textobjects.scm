(function_declaration
  body: (block "{" (_)* @function.inside "}")) @function.around

(struct_declaration
  (struct_body "{" (_)* @class.inside "}")) @class.around

(struct_declaration
  (tuple_struct_body "(" (_)* @class.inside ")")) @class.around

(enum_declaration
  (enum_body "{" (_)* @class.inside "}")) @class.around

(trait_declaration
  (trait_body "{" (_)* @class.inside "}")) @class.around

(def_declaration
  (def_body "{" (_)* @class.inside "}")) @class.around

(line_comment)+ @comment.around
(block_comment) @comment.around
