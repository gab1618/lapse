---@meta

---@alias Event
---| "pre-evaluation"
---| "pre-parsing"
---| "pre-execution"
---| "post-execution"

---@class Hooks
Hooks = {}

---@alias InputHandlerPayload
---| string
---| Lapse.Section
---| ExecutionResult

---@class AddHookInput
---@field event Event
---@field handler fun(payload: InputHandlerPayload): InputHandlerPayload | nil

---@param input AddHookInput
function Hooks:add(input) end
