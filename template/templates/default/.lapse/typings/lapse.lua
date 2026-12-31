---@meta

---@class ExecutionResult
---@field text string
---@field status number
---@field headers Headers
---@field timestamp number
---@field duration number
---@field section Lapse.Section
local ExecutionResult = {}
---@class Lapse
local Lapse = {}

---@alias Headers table<integer, Header>

---@class Header
---@field name string
---@field value string

---@class Lapse.HttpSection
---@field url string
---@field method string
---@field headers Headers
---@field body string
---@field is_executable true
---@field kind "http"

---@class Lapse.MultipartSection
---@field url string
---@field headers Headers
---@field body table
---@field is_executable true
---@field kind "multipart"

---@class Lapse.DocSection
---@field content string
---@field is_executable false
---@field kind "doc"

---@alias Lapse.Section
---| Lapse.HttpSection
---| Lapse.MultipartSection
---| Lapse.DocSection

---@alias ExecutionStage
---| "pre-evaluation"
---| "pre-parsing"
---| "pre-execution"
---| "post-execution"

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
