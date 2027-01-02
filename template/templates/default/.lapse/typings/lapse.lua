---@meta

---@class Lapse
Lapse = {}

---Gets a document and returns its raw contents
---@param name string
---@return string
function Lapse:get_document(name) end

---Evaluates a document, replacing every lua interpolation with the resolved values
---@param content string
---@return string
function Lapse:eval_document(content) end

---Parses a document, returning the list of sections
---@param content string
---@return table<integer, Lapse.Section>
function Lapse:parse_document(content) end

---Executes a section
---@param section Lapse.Section
---@return ExecutionResult
function Lapse:execute_section(section) end

---Executes a document, given its name. TODO: add the return type
---@param name string
---@return any
function Lapse:execute_document(name) end
