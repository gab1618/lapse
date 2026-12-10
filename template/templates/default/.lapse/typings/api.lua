---@meta

---@class ExecutionResult
---@field text string
---@field status number
---@field headers table
---@field timestamp number
---@field duration number
---@field resolved_request string
local ExecutionResult = {}

---@class Lapse
local Lapse = {}

---@param request string
---@return ExecutionResult
function Lapse:request(request) end

---@param name string
---@return string
function Lapse:get_request(name) end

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
