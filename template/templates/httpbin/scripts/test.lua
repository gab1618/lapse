local request = Lapse:get_document("get")
local result = Lapse:execute_section(request)
print(result.status)
print(result.text)
print(result.section)

for k, v in pairs(result.headers) do
  print(k, v)
end
