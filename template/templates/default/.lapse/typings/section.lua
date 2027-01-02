---@meta

---@class ExecutionResult
---@field text string
---@field status number
---@field headers Headers
---@field timestamp number
---@field duration number
---@field section Lapse.Section
local ExecutionResult = {}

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
