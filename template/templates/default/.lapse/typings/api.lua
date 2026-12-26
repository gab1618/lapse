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

---@class Lapse.GraphQLSection
---@field url string
---@field headers Headers
---@field query string
---@field variables table<string, any>
---@field is_executable true
---@field kind "graphql"

---@alias Lapse.Section
---| Lapse.HttpSection
---| Lapse.MultipartSection
---| Lapse.DocSection
---| Lapse.GraphQLSection

---@param name string
---@return table<integer, Lapse.Section>
function Lapse:get_document(name) end

---@param section Lapse.Section
---@return ExecutionResult
function Lapse:execute(section) end

---@param section Lapse.Section
---@return boolean
function Lapse:is_executable(section) end

---@class Json
Json = {}

---Decodes a JSON string into a Lua value. JSON `null` becomes a null sentinel
---that compares equal to `Json:decode("null")` and encodes back to `null`
---@param content string
---@return any
function Json:decode(content) end

---Encodes a Lua value into a JSON string
---@param value any
---@return string
function Json:encode(value) end
