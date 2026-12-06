#!/usr/bin/env lua
-- from velatura (github.com/pxdritz1/velatura), itself built on impasto, GPL-3.0;
-- ported from python, which spent most of its time starting up.

-- One track's lyrics from lrclib.net, timed per line when it has them.
--
-- Usage: lyrics.lua <artist> <title> <album> <seconds>
--
-- Prints {"available": true, "synced": bool, "instrumental": bool, "lines":
-- [{"t": seconds, "text": "..."}]} (t is -1 for unsynced lyrics) or
-- {"available": false, "reason": "missing" | "network"}.
--
-- Answers are cached in the state directory, a miss for a week, so a track
-- asked for again costs nothing. A failure is not cached: the shell asks
-- again on its own schedule.

local here = arg[0]:match("(.*/)") or "./"
package.path = here .. "lib/?.lua;" .. package.path
local json = require("json")
local http = require("http")

local ENDPOINT = "https://lrclib.net/api"
local TIMEOUT = 8
local AGENT = "octopus (github.com/pxotitas/octopus)"
local MISS_TTL = 7 * 24 * 3600
local RETRY_AFTER = 2
local NOISE = { "official", "lyric", "audio", "video", "visualizer", "visualiser", "hd", "4k", "mv" }
local BUSY = {}

local v = json.v

local function trim(s)
  return (s:gsub("^%s+", ""):gsub("%s+$", ""))
end

local function folded(text)
  return trim(text:lower():gsub("[^%w\128-\255]+", " "))
end

-- " - ", " – " or " — " with the spaces around it: start and end
local function find_dash(s)
  local best
  for _, dash in ipairs({ "-", "\226\128\147", "\226\128\148" }) do
    local a, b = s:find("%s+" .. dash:gsub("%-", "%%-") .. "%s+")
    if a and (not best or a < best[1]) then best = { a, b } end
  end
  if best then return best[1], best[2] end
end

local function split_dash(s)
  local a, b = find_dash(s)
  if not a then return { s } end
  return { s:sub(1, a - 1), s:sub(b + 1) }
end

-- what video sites add: (Official Video), [Lyric Video], (HD)…
local function strip_noise(title)
  return (title:gsub("%s*([%(%[])([^%)%]]*)([%)%]])", function(_, inside)
    local word = inside:lower()
    for _, n in ipairs(NOISE) do
      if word:sub(1, #n) == n then return "" end
    end
  end))
end

local function strip_brackets(title)
  return (title:gsub("%s*[%(%[][^%)%]]*[%)%]]", ""))
end

-- what a video title adds after a bar: the channel, the series
local function strip_tail(title)
  local a = title:find("%s+|") or title:find("%s+\239\189\156")
  if a then return title:sub(1, a - 1) end
  return title
end

local function clean(artist, title)
  artist = trim(artist:gsub("%s*%-%s*Topic$", ""))
  title = trim(strip_noise(strip_tail(title)))
  local parts = split_dash(title)
  if #parts == 2 and (artist == "" or folded(parts[1]) == folded(artist)) then
    artist, title = trim(parts[1]), trim(parts[2])
  end
  return artist, title
end

local function ask(path, params)
  local body, status = http.get(ENDPOINT .. "/" .. path .. "?" .. http.query(params), TIMEOUT, AGENT)
  if status == 0 or status >= 500 or status == 429 then
    error(BUSY)
  end
  if status >= 400 or not body then return nil end
  local ok, value = pcall(json.decode, body)
  if not ok then error(BUSY) end
  return value
end

local function lookup(artist, title, album, seconds, sent)
  local found, busy = {}, false
  local wanted = folded(title)
  local heard = " " .. folded(sent ~= "" and sent or (artist .. " " .. title)) .. " "

  local function fits(entry)
    if entry == json.null or type(entry) ~= "table" then return false end
    if not (v(entry.syncedLyrics) or v(entry.plainLyrics) or v(entry.instrumental)) then return false end
    local off = math.abs((v(entry.duration) or 0) - seconds)
    if seconds > 0 and off > 8 then return false end
    local name = folded(v(entry.trackName) or "")
    if name:find(wanted, 1, true) then return true end
    local singer = folded(v(entry.artistName) or "")
    return seconds > 0 and off <= 2 and name ~= "" and singer ~= ""
      and heard:find(" " .. name .. " ", 1, true) ~= nil
      and heard:find(" " .. singer .. " ", 1, true) ~= nil
  end

  local function take(results)
    for _, entry in ipairs(results) do
      if fits(entry) then found[#found + 1] = entry end
    end
  end

  local function try(path, params)
    local ok, result = pcall(ask, path, params)
    if ok then return result end
    if result == BUSY then busy = true return nil end
    error(result)
  end

  if seconds > 0 and artist ~= "" then
    local params = { artist_name = artist, track_name = title, duration = math.floor(seconds + 0.5) }
    if album ~= "" then params.album_name = album end
    local one = try("get", params)
    if one then take({ one }) end
    if found[1] and v(found[1].syncedLyrics) then return found[1] end
  end

  local parts = split_dash(trim(strip_brackets(title)))
  local song = trim(parts[#parts])
  local questions = { artist ~= "" and { track_name = title, artist_name = artist } or { track_name = title },
                      { q = trim(artist .. " " .. title) } }
  if song ~= "" and song ~= title then questions[#questions + 1] = { track_name = song } end
  for _, params in ipairs(questions) do
    local results = try("search", params)
    if type(results) == "table" then take(results) end
    local synced = false
    for _, e in ipairs(found) do if v(e.syncedLyrics) then synced = true end end
    if synced then break end
  end

  if #found == 0 then
    if busy then error(BUSY) end
    return nil
  end
  table.sort(found, function(a, b)
    local sa, sb = v(a.syncedLyrics) and 0 or 1, v(b.syncedLyrics) and 0 or 1
    if sa ~= sb then return sa < sb end
    local oa = seconds > 0 and math.abs((v(a.duration) or 0) - seconds) or 0
    local ob = seconds > 0 and math.abs((v(b.duration) or 0) - seconds) or 0
    return oa < ob
  end)
  return found[1]
end

local function parse(entry)
  if v(entry.instrumental) then
    return { available = true, synced = false, instrumental = true, lines = json.array() }
  end
  local lines = json.array()
  for raw in ((v(entry.syncedLyrics) or "") .. "\n"):gmatch("([^\n]*)\n") do
    local text = trim(raw:gsub("%[%d+:%d+%.?%d*%]", ""))
    for minutes, secs in raw:gmatch("%[(%d+):(%d+%.?%d*)%]") do
      lines[#lines + 1] = { t = tonumber(minutes) * 60 + tonumber(secs) + 0.0, text = text }
    end
  end
  if #lines > 0 then
    table.sort(lines, function(a, b) return a.t < b.t end)
    return { available = true, synced = true, instrumental = false, lines = lines }
  end
  local plain, any = json.array(), false
  for raw in ((v(entry.plainLyrics) or "") .. "\n"):gmatch("([^\n]*)\n") do
    local line = trim(raw)
    if line ~= "" then any = true end
    plain[#plain + 1] = { t = -1, text = line }
  end
  if any then
    return { available = true, synced = false, instrumental = false, lines = plain }
  end
end

-- FNV-1a, 64 bits, for the cache's file names
local function key_of(text)
  local hash = -3750763034362895579
  for i = 1, #text do
    hash = (hash ~ text:byte(i)) * 1099511628211
  end
  return string.format("%016x", hash)
end

local function cache_dir()
  local base = os.getenv("XDG_STATE_HOME") or (os.getenv("HOME") .. "/.local/state")
  local path = base .. "/octopus/lyrics"
  os.execute("mkdir -p " .. http.quote(path))
  return path
end

local function read_file(path)
  local f = io.open(path, "r")
  if not f then return nil end
  local text = f:read("a")
  f:close()
  return text
end

local function report(artist, title, album, seconds)
  local sent = artist .. " " .. title
  artist, title = clean(artist, title)
  if title == "" then return { available = false, reason = "missing" } end

  local path = cache_dir() .. "/" .. key_of(table.concat({ artist, title, album, tostring(math.floor(seconds + 0.5)) }, "\n")) .. ".json"
  local kept = read_file(path)
  if kept then
    local ok, value = pcall(json.decode, kept)
    if ok and type(value) == "table" then
      if value.available or (value.reason == "missing" and os.time() - (v(value.at) or 0) < MISS_TTL) then
        value.at = nil
        if value.lines and #value.lines == 0 then value.lines = json.array() end
        return value
      end
    end
  end

  local ok, entry = pcall(lookup, artist, title, album, seconds, sent)
  if not ok and entry == BUSY then
    os.execute("sleep " .. RETRY_AFTER)
    ok, entry = pcall(lookup, artist, title, album, seconds, sent)
  end
  if not ok then
    if entry ~= BUSY then io.stderr:write("lyrics: " .. tostring(entry) .. "\n") end
    return { available = false, reason = "network" }
  end
  local result = (entry and parse(entry)) or { available = false, reason = "missing" }
  result.at = os.time()
  local staging = path .. ".tmp"
  local f = io.open(staging, "w")
  if f then
    f:write(json.encode(result))
    f:close()
    os.rename(staging, path)
  end
  result.at = nil
  return result
end

local a = { arg[1] or "", arg[2] or "", arg[3] or "", arg[4] or "" }
local length = tonumber(a[4]) or 0
local ok, result = pcall(report, a[1], a[2], a[3], length)
if not ok then
  io.stderr:write("lyrics failed: " .. tostring(result) .. "\n")
  result = { available = false, reason = "network" }
end
print(json.encode(result))
