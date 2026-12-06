#!/usr/bin/env lua
-- from impasto (github.com/andreumassanet/impasto), GPL-3.0; ported from python.

-- List every emoji with its name, keywords, group and skin tones.
--
-- Usage: emoji.lua [language] [--tsv]
--
-- The sequences and groups come from emoji-test.txt (unicode-emoji). Names
-- come from the CLDR annotations (unicode-cldr-annotations) in the given
-- language; keywords in it, in the system's language and in English, so a
-- search finds an emoji in any of them. A flag is named after its country,
-- from iso-codes. Skin-tone variants are folded into their base emoji as
-- `tones`, five glyphs from light to dark. The data is looked for in
-- /usr/share and in every XDG data dir, so NixOS finds it too.

local here = arg[0]:match("(.*/)") or "./"
package.path = here .. "lib/?.lua;" .. package.path
local json = require("json")

local VARIATION = "\239\184\143"
local TONES = {}
for code = 0x1F3FB, 0x1F3FF do TONES[#TONES + 1] = utf8.char(code) end
local TONE_INDEX = {}
for i, t in ipairs(TONES) do TONE_INDEX[t] = i end

local function data_dirs()
  local dirs, seen = {}, {}
  local function add(d)
    if d and d ~= "" and not seen[d] then
      seen[d] = true
      dirs[#dirs + 1] = d
    end
  end
  add("/usr/share")
  add((os.getenv("XDG_DATA_HOME") or ((os.getenv("HOME") or "") .. "/.local/share")))
  for d in (os.getenv("XDG_DATA_DIRS") or ""):gmatch("[^:]+") do add(d) end
  add("/run/current-system/sw/share")
  add((os.getenv("HOME") or "") .. "/.nix-profile/share")
  add("/etc/profiles/per-user/" .. (os.getenv("USER") or "") .. "/share")
  return dirs
end
local DIRS = data_dirs()

local function find(relative)
  for _, d in ipairs(DIRS) do
    local path = d .. "/" .. relative
    local f = io.open(path, "rb")
    if f then
      f:close()
      return path
    end
  end
end

local function read(path)
  if not path then return nil end
  local f = io.open(path, "rb")
  if not f then return nil end
  local text = f:read("a")
  f:close()
  return text
end

-- lowercase without accents, so `corazon` finds `corazón`
local ACCENTS = {
  ["à"] = "a", ["á"] = "a", ["â"] = "a", ["ã"] = "a", ["ä"] = "a", ["å"] = "a",
  ["ç"] = "c", ["è"] = "e", ["é"] = "e", ["ê"] = "e", ["ë"] = "e",
  ["ì"] = "i", ["í"] = "i", ["î"] = "i", ["ï"] = "i", ["ñ"] = "n",
  ["ò"] = "o", ["ó"] = "o", ["ô"] = "o", ["õ"] = "o", ["ö"] = "o",
  ["ù"] = "u", ["ú"] = "u", ["û"] = "u", ["ü"] = "u", ["ý"] = "y", ["ÿ"] = "y",
  ["À"] = "a", ["Á"] = "a", ["Â"] = "a", ["Ã"] = "a", ["Ä"] = "a", ["Å"] = "a",
  ["Ç"] = "c", ["È"] = "e", ["É"] = "e", ["Ê"] = "e", ["Ë"] = "e",
  ["Ì"] = "i", ["Í"] = "i", ["Î"] = "i", ["Ï"] = "i", ["Ñ"] = "n",
  ["Ò"] = "o", ["Ó"] = "o", ["Ô"] = "o", ["Õ"] = "o", ["Ö"] = "o",
  ["Ù"] = "u", ["Ú"] = "u", ["Û"] = "u", ["Ü"] = "u", ["Ý"] = "y",
}

local function fold(text)
  return (text:lower():gsub("[\195][\128-\191]", function(c) return ACCENTS[c] or c end))
end

local function bare(glyph)
  return (glyph:gsub(VARIATION, ""))
end

local ENTITIES = { amp = "&", lt = "<", gt = ">", quot = '"', apos = "'" }

local function unescape(s)
  return (s:gsub("&(#?x?)(%w+);", function(kind, body)
    if kind == "#x" then return utf8.char(tonumber(body, 16)) end
    if kind == "#" then return utf8.char(tonumber(body)) end
    return ENTITIES[body] or ("&" .. body .. ";")
  end))
end

local function trim(s) return (s:gsub("^%s+", ""):gsub("%s+$", "")) end

-- glyph without variation selectors -> { name, keywords }
local function annotations(language)
  local result = {}
  for _, part in ipairs({ "annotations", "annotationsDerived" }) do
    local text = read(find("unicode/cldr/common/" .. part .. "/" .. language .. ".xml"))
    if text then
      local names, keywords = {}, {}
      for attrs, body in text:gmatch("<annotation ([^>]*)>([^<]*)</annotation>") do
        local cp = attrs:match('cp="([^"]*)"')
        if cp then
          local glyph = bare(unescape(cp))
          body = trim(unescape(body))
          if attrs:find('type="tts"', 1, true) then
            names[glyph] = body
          else
            keywords[glyph] = trim((body:gsub("%s*|%s*", " ")))
          end
        end
      end
      for glyph, name in pairs(names) do
        if not result[glyph] then result[glyph] = { name, keywords[glyph] or "" } end
      end
    end
  end
  return result
end

-- a gettext catalog: original -> translation
local function catalog(language, domain)
  local data = read(find("locale/" .. language .. "/LC_MESSAGES/" .. domain .. ".mo"))
  if not data or #data < 28 then return {} end
  local magic = string.unpack("<I4", data, 1)
  local e = magic == 0x950412de and "<" or ">"
  local count, originals, translations = string.unpack(e .. "I4I4I4", data, 9)
  local map = {}
  for i = 0, count - 1 do
    local olen, ooff = string.unpack(e .. "I4I4", data, originals + i * 8 + 1)
    local tlen, toff = string.unpack(e .. "I4I4", data, translations + i * 8 + 1)
    map[data:sub(ooff + 1, ooff + olen)] = data:sub(toff + 1, toff + tlen)
  end
  return map
end

-- flag glyph -> country name in the language, from iso-codes
local function countries(language)
  local text = read(find("iso-codes/json/iso_3166-1.json"))
  if not text then return {} end
  local ok, table_ = pcall(json.decode, text)
  if not ok or type(table_) ~= "table" then return {} end
  local translate = catalog(language, "iso_3166-1")
  local out = {}
  for _, entry in ipairs(table_["3166-1"] or {}) do
    if entry.flag then
      local name = json.v(entry.common_name) or entry.name
      out[entry.flag] = translate[name] or name
    end
  end
  return out
end

local function split_zwj(key)
  local parts = {}
  for part in (key .. "\226\128\141"):gmatch("(.-)\226\128\141") do parts[#parts + 1] = part end
  return parts
end

-- a joined sequence CLDR does not name, named after its parts
local function compose(key, names)
  local parts = split_zwj(key)
  if #parts < 2 then return "" end
  local out = {}
  for _, part in ipairs(parts) do
    local entry = names[part]
    if not entry or entry[1] == "" then return "" end
    out[#out + 1] = entry[1]
  end
  return table.concat(out, ", ")
end

-- index of the one skin tone in a sequence, or nil with none or several
local function tone_of(glyph)
  local found
  for _, c in utf8.codes(glyph) do
    local t = TONE_INDEX[utf8.char(c)]
    if t then
      if found and found ~= t then return nil end
      found = t
    end
  end
  return found
end

local function without_tones(glyph)
  local out = {}
  for _, c in utf8.codes(glyph) do
    local ch = utf8.char(c)
    if not TONE_INDEX[ch] then out[#out + 1] = ch end
  end
  return table.concat(out)
end

local function system_language()
  local locale = os.getenv("LC_MESSAGES") or os.getenv("LANG") or ""
  local lang = locale:match("^([^_.]+)")
  return lang ~= nil and lang ~= "" and lang or "en"
end

local function capitalize(s)
  local first = s:match("^[%z\1-\127\194-\244][\128-\191]*") or ""
  return first:upper() .. s:sub(#first + 1)
end

local function read_all(language)
  local source = read(find("unicode/emoji/emoji-test.txt"))
  if not source then
    io.stderr:write("emoji: emoji-test.txt not found in any data dir\n")
    return {}
  end
  local localn = annotations(language)
  local english = language ~= "en" and annotations("en") or localn
  local spoken = system_language()
  local system = (spoken ~= language and spoken ~= "en") and annotations(spoken) or {}
  local flags = countries(language)
  local system_flags = next(system) and countries(spoken) or {}

  local emoji, by_bare = {}, {}
  local group, subgroup = "", ""
  for line in source:gmatch("[^\n]+") do
    local g = line:match("^# group:%s*(.-)%s*$")
    local s = line:match("^# subgroup:%s*(.-)%s*$")
    if g then
      group = g
    elseif s then
      subgroup = s
    elseif group ~= "Component" and line:find("; fully-qualified", 1, true) and not line:find("^#") then
      local glyph, unicode_name = line:match("#%s*(%S+)%s+E%S+%s+(.-)%s*$")
      if glyph then
        if tone_of(glyph) or without_tones(glyph) ~= glyph then
          local tone = tone_of(glyph)
          local base = by_bare[bare(without_tones(glyph))]
          if tone and base then base.tones[tone] = glyph end
        else
          local key = bare(glyph)
          local sys = system[key] or { "", "" }
          local system_name = system_flags[glyph] or sys[1]
          local entry = localn[key] or { "", "" }
          local name, words = entry[1], entry[2]
          if name == "" and language ~= "en" then name = compose(key, localn) end
          local eng = english[key] or { unicode_name, "" }
          if group == "Flags" and flags[glyph] then name = flags[glyph] end
          if name == "" then name = eng[1] end
          local item = {
            glyph = glyph,
            name = capitalize(name),
            group = group,
            tones = { "", "", "", "", "" },
            keywords = fold(table.concat({
              name, words, eng[1], eng[2], unicode_name, system_name, sys[2],
              (subgroup:gsub("%-", " ")), group,
            }, " ")),
          }
          emoji[#emoji + 1] = item
          by_bare[key] = item
        end
      end
    end
  end
  for _, item in ipairs(emoji) do
    local full = true
    for _, t in ipairs(item.tones) do if t == "" then full = false end end
    if not full then item.tones = nil end
  end
  return emoji
end

local tsv, language = false, "en"
for _, a in ipairs(arg) do
  if a == "--tsv" then
    tsv = true
  elseif a:sub(1, 2) ~= "--" then
    language = a
  end
end
-- settings may carry a full locale (pt-BR, en_US.UTF-8); CLDR uses the subtag
language = language:match("^([^._-]+)") or "en"

local ok, emoji = pcall(read_all, language)
if not ok then
  io.stderr:write("emoji: " .. tostring(emoji) .. "\n")
  emoji = {}
end
if tsv then
  local out = {}
  for _, item in ipairs(emoji) do
    out[#out + 1] = item.glyph .. "\t" .. item.name .. "\t" .. item.keywords
  end
  io.write(table.concat(out, "\n"), #out > 0 and "\n" or "")
else
  io.write(json.encode(json.array(emoji)))
end
