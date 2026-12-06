-- GET through curl, which octopus needs anyway: no TLS to carry in Lua.

local http = {}

function http.quote(s)
  return "'" .. tostring(s):gsub("'", "'\\''") .. "'"
end

function http.encode(s)
  return (tostring(s):gsub("[^%w%-%._~]", function(c)
    return string.format("%%%02X", c:byte())
  end))
end

-- "a=1&b=2" from a table, in a stable order
function http.query(params, order)
  local keys = order
  if not keys then
    keys = {}
    for k in pairs(params) do keys[#keys + 1] = k end
    table.sort(keys)
  end
  local parts = {}
  for _, k in ipairs(keys) do
    if params[k] ~= nil then
      parts[#parts + 1] = http.encode(k) .. "=" .. http.encode(params[k])
    end
  end
  return table.concat(parts, "&")
end

-- starts a GET and returns at once: several run side by side until finished
function http.start(url, timeout, agent)
  local command = "curl -sS --compressed --max-time " .. (timeout or 10)
    .. (agent and (" -A " .. http.quote(agent)) or "")
    .. " -w '\\n%{http_code}' " .. http.quote(url) .. " 2>/dev/null"
  return io.popen(command)
end

-- body, status (0 when nothing answered)
function http.finish(pipe)
  if not pipe then return nil, 0 end
  local out = pipe:read("a") or ""
  pipe:close()
  local body, code = out:match("^(.*)\n(%d%d%d)$")
  if not body then return nil, 0 end
  return body, tonumber(code)
end

function http.get(url, timeout, agent)
  return http.finish(http.start(url, timeout, agent))
end

return http
