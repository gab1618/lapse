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

---@class PreEvalExecutionCtx
---@field stage "pre-evaluation"
---@field payload string

---@class PreParsingExecutionCtx
---@field stage "pre-parsing"
---@field payload string

---@class PreExeExecutionCtx
---@field stage "pre-execution"
---@field payload Lapse.Section

---@class PostExeExecutionCtx
---@field stage "post-execution"
---@field payload ExecutionResult

---@alias ExecutionContext
---| PreEvalExecutionCtx
---| PreParsingExecutionCtx
---| PreExeExecutionCtx
---| PostExeExecutionCtx
---| nil

---@param name string
---@return table<integer, Lapse.Section>
function Lapse:get_document(name) end

---@param section Lapse.Section
---@return ExecutionResult
function Lapse:execute_section(section) end
