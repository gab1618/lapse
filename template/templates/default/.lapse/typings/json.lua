---@meta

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
