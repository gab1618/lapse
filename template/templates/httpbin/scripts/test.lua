local request = Lapse:get_section("get")
local result = Lapse:execute(request)
print(result.status)
print(result.text)
print(result.section)

for k, v in pairs(result.headers) do
  print(k, v)
end
