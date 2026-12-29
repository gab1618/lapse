---@meta

---@alias Event
---| "pre-evaluation"
---| "pre-parsing"
---| "pre-execution"
---| "post-execution"

---@class Hooks
Hooks = {}

---@alias HookHandler fun(ctx: HookHandlerCtx): HookHandlerCtx | nil

---@class HookHandlerCtx
---@field stage Event
---@field payload HandlerPayload

---@alias HandlerPayload
---| string
---| Lapse.Section
---| ExecutionResult

---@class AddHookInput
---@field event Event
---@field handler HookHandler

---@param input AddHookInput
function Hooks:add(input) end
