#!/usr/bin/env lua
-- from velatura (github.com/pxdritz1/velatura), GPL-3.0; ported from python.

-- The weather from Open-Meteo (open-meteo.com): no key, a week back and two
-- ahead, so the dash can answer "yesterday" or "next thursday".
--
-- With no place configured, the place comes from the IP (ipwho.is), which is
-- only approximate; a named place goes through Open-Meteo's geocoding, and
-- "lat,lon" is used as is. The place that answered is always reported back.
--
-- Any failure is reported as unavailable, never as a guessed value.

local here = arg[0]:match("(.*/)") or "./"
package.path = here .. "lib/?.lua;" .. package.path
local json = require("json")
local http = require("http")
local v = json.v

local LANG = os.getenv("OCTOPUS_LANG") or "pt"
local TIMEOUT = 12
local PAST_DAYS, FUTURE_DAYS = 7, 14
local UNIT = "celsius"
local CACHE = (os.getenv("XDG_CACHE_HOME") or (os.getenv("HOME") .. "/.cache")) .. "/octopus/place.json"
local PLACE_TTL = 6 * 3600
local PLACE_NOT_FOUND = {}

-- WMO weather codes: (ligature by day, by night, pt, en)
local CODES = {
  [0] = { "clear_day", "clear_night", "céu limpo", "clear sky" },
  [1] = { "partly_cloudy_day", "partly_cloudy_night", "quase limpo", "mostly clear" },
  [2] = { "partly_cloudy_day", "partly_cloudy_night", "parcialmente nublado", "partly cloudy" },
  [3] = { "cloud", "cloud", "nublado", "overcast" },
  [45] = { "foggy", "foggy", "neblina", "fog" },
  [48] = { "foggy", "foggy", "neblina com geada", "freezing fog" },
  [51] = { "rainy_light", "rainy_light", "garoa fraca", "light drizzle" },
  [53] = { "rainy_light", "rainy_light", "garoa", "drizzle" },
  [55] = { "rainy_light", "rainy_light", "garoa forte", "heavy drizzle" },
  [56] = { "rainy_light", "rainy_light", "garoa congelante", "freezing drizzle" },
  [57] = { "rainy_light", "rainy_light", "garoa congelante forte", "heavy freezing drizzle" },
  [61] = { "rainy_light", "rainy_light", "chuva fraca", "light rain" },
  [63] = { "rainy", "rainy", "chuva", "rain" },
  [65] = { "rainy", "rainy", "chuva forte", "heavy rain" },
  [66] = { "rainy", "rainy", "chuva congelante", "freezing rain" },
  [67] = { "rainy", "rainy", "chuva congelante forte", "heavy freezing rain" },
  [71] = { "weather_snowy", "weather_snowy", "neve fraca", "light snow" },
  [73] = { "weather_snowy", "weather_snowy", "neve", "snow" },
  [75] = { "weather_snowy", "weather_snowy", "neve forte", "heavy snow" },
  [77] = { "weather_snowy", "weather_snowy", "grãos de neve", "snow grains" },
  [80] = { "rainy_light", "rainy_light", "pancadas fracas", "light showers" },
  [81] = { "rainy", "rainy", "pancadas de chuva", "showers" },
  [82] = { "rainy", "rainy", "pancadas fortes", "heavy showers" },
  [85] = { "weather_snowy", "weather_snowy", "pancadas de neve", "snow showers" },
  [86] = { "weather_snowy", "weather_snowy", "pancadas fortes de neve", "heavy snow showers" },
  [95] = { "thunderstorm", "thunderstorm", "trovoada", "thunderstorm" },
  [96] = { "thunderstorm", "thunderstorm", "trovoada com granizo", "thunderstorm with hail" },
  [99] = { "thunderstorm", "thunderstorm", "trovoada forte com granizo", "heavy thunderstorm with hail" },
}

local MOONS = {
  pt = { "lua nova", "lua crescente", "quarto crescente", "crescente gibosa",
         "lua cheia", "minguante gibosa", "quarto minguante", "lua minguante" },
  en = { "new moon", "waxing crescent", "first quarter", "waxing gibbous",
         "full moon", "waning gibbous", "last quarter", "waning crescent" },
}

local AQI = {
  pt = { "boa", "razoável", "moderada", "ruim", "muito ruim", "péssima" },
  en = { "good", "fair", "moderate", "poor", "very poor", "extremely poor" },
}

local function lang() return LANG == "pt" and "pt" or "en" end

local function icon(code, day)
  local entry = CODES[v(code)]
  if not entry then return "cloud" end
  return day == false and entry[2] or entry[1]
end

local function describe(code)
  local entry = CODES[v(code)]
  if not entry then return "" end
  return LANG == "pt" and entry[3] or entry[4]
end

local function round(x, places)
  x = v(x)
  if x == nil then return 0 end
  local m = 10 ^ (places or 0)
  local r = math.floor(x * m + 0.5) / m
  if not places or places == 0 then return math.tointeger(r) or r end
  return r
end

local function get(url)
  local body, status = http.get(url, TIMEOUT)
  if not body or status ~= 200 or body == "" then
    error("no answer from " .. url .. " (" .. tostring(status) .. ")")
  end
  return json.decode(body)
end

local function read_file(path)
  local f = io.open(path, "r")
  if not f then return nil end
  local text = f:read("a")
  f:close()
  return text
end

local function trim(s) return (s:gsub("^%s+", ""):gsub("%s+$", "")) end

-- name, region, latitude, longitude; cached for a while
local function locate(place)
  local key = trim(place):lower()
  local text = read_file(CACHE)
  if text then
    local ok, cached = pcall(json.decode, text)
    if ok and type(cached) == "table" and cached.key == key and os.time() - (v(cached.at) or 0) < PLACE_TTL then
      local p = cached.place
      return p[1], p[2], p[3], p[4]
    end
  end

  local found
  local lat, lon = key:match("^%s*(-?[%d%.]+)%s*,%s*(-?[%d%.]+)%s*$")
  if key == "" then
    local data = get("https://ipwho.is/?fields=success,city,country,latitude,longitude")
    if data.success == false then error("ipwho.is could not place this address") end
    found = { v(data.city) or "", v(data.country) or "", data.latitude, data.longitude }
  elseif lat and tonumber(lat) and tonumber(lon) then
    found = { trim(place), "", tonumber(lat), tonumber(lon) }
  else
    -- a name is only matched in the language asked for ("Lisboa" is not "Lisbon")
    local results, seen, pipes = {}, {}, {}
    for _, language in ipairs({ LANG, "pt", "en" }) do
      if not seen[language] then
        seen[language] = true
        local query = http.query({ name = trim(place), count = 10, language = language }, { "name", "count", "language" })
        pipes[#pipes + 1] = http.start("https://geocoding-api.open-meteo.com/v1/search?" .. query, TIMEOUT)
      end
    end
    for _, pipe in ipairs(pipes) do
      local body, status = http.finish(pipe)
      if status ~= 200 or not body then error("geocoding answered " .. tostring(status)) end
      local data = json.decode(body)
      for _, r in ipairs(v(data.results) or {}) do results[#results + 1] = r end
    end
    if #results == 0 then error(PLACE_NOT_FOUND) end
    -- namesakes come in no useful order; the biggest is the likeliest
    table.sort(results, function(a, b) return (v(a.population) or 0) > (v(b.population) or 0) end)
    local r = results[1]
    found = { r.name, v(r.country) or "", r.latitude, r.longitude }
  end

  os.execute("mkdir -p " .. http.quote(CACHE:match("(.*)/")))
  local f = io.open(CACHE, "w")
  if f then
    f:write(json.encode({ key = key, at = os.time(), place = json.array(found) }))
    f:close()
  end
  return found[1], found[2], found[3], found[4]
end

-- days since 1970 for "YYYY-MM-DD", at noon so time zones never shift it
local function day_number(iso)
  local y, m, d = iso:match("^(%d+)-(%d+)-(%d+)")
  return math.floor(os.time({ year = tonumber(y), month = tonumber(m), day = tonumber(d), hour = 12 }) / 86400)
end

local KNOWN_NEW = day_number("2000-01-06")
local CYCLE = 29.530588853

local function moon(iso)
  return ((day_number(iso) - KNOWN_NEW) % CYCLE) / CYCLE
end

local function moon_name(fraction)
  return MOONS[lang()][math.floor(fraction * 8 + 0.5) % 8 + 1]
end

-- Monday 0, as python's weekday()
local function weekday(iso)
  local y, m, d = iso:match("^(%d+)-(%d+)-(%d+)")
  local wday = os.date("*t", os.time({ year = tonumber(y), month = tonumber(m), day = tonumber(d), hour = 12 })).wday
  return (wday + 5) % 7
end

local function hhmm(iso)
  iso = v(iso)
  return iso and iso:sub(12, 16) or ""
end

local function forecast_url(lat, lon)
  local params = {
    latitude = lat, longitude = lon, timezone = "auto",
    past_days = PAST_DAYS, forecast_days = FUTURE_DAYS + 1,
    wind_speed_unit = "kmh", temperature_unit = UNIT,
    current = table.concat({
      "temperature_2m", "apparent_temperature", "relative_humidity_2m", "is_day",
      "precipitation", "weather_code", "cloud_cover", "pressure_msl",
      "wind_speed_10m", "wind_direction_10m", "wind_gusts_10m", "uv_index", "visibility",
    }, ","),
    hourly = "temperature_2m,weather_code,precipitation_probability,is_day",
    daily = table.concat({
      "weather_code", "temperature_2m_max", "temperature_2m_min", "precipitation_sum",
      "precipitation_probability_max", "wind_speed_10m_max", "wind_gusts_10m_max",
      "wind_direction_10m_dominant", "uv_index_max", "sunrise", "sunset",
    }, ","),
  }
  return "https://api.open-meteo.com/v1/forecast?" .. http.query(params)
end

local function air_url(lat, lon)
  return "https://air-quality-api.open-meteo.com/v1/air-quality?"
    .. http.query({ latitude = lat, longitude = lon, timezone = "auto", current = "european_aqi,pm2_5,pm10" })
end

local function air(pipe)
  local body, status = http.finish(pipe)
  local ok, data = pcall(json.decode, body or "")
  if status ~= 200 or not ok or type(data) ~= "table" or type(data.current) ~= "table" then return json.null end
  local current = data.current
  local index = v(current.european_aqi)
  if not index then return json.null end
  local level = 0
  for _, edge in ipairs({ 20, 40, 60, 80, 100 }) do
    if index > edge then level = level + 1 end
  end
  level = math.min(5, level)
  return {
    index = round(index),
    label = AQI[lang()][level + 1],
    level = level,
    pm25 = round(current.pm2_5),
    pm10 = round(current.pm10),
  }
end

local function report(place)
  local name, region, lat, lon = locate(place)
  -- the air quality comes in while the forecast is read
  local air_pipe = http.start(air_url(lat, lon), TIMEOUT)
  local data = get(forecast_url(lat, lon))
  local now, daily, hourly = data.current, data.daily, data.hourly
  local today = now.time:sub(1, 10)
  local today_n = day_number(today)
  local this_hour = now.time:sub(1, 13)

  local hours_by_day, upcoming = {}, json.array()
  for i, stamp in ipairs(hourly.time) do
    local entry = {
      hour = tonumber(stamp:sub(12, 13)),
      temperature = round(hourly.temperature_2m[i]),
      icon = icon(hourly.weather_code[i], v(hourly.is_day[i]) == 1),
      rain = round(hourly.precipitation_probability[i]),
    }
    local day = stamp:sub(1, 10)
    hours_by_day[day] = hours_by_day[day] or json.array()
    table.insert(hours_by_day[day], entry)
    if this_hour <= stamp:sub(1, 13) and #upcoming < 24 then
      upcoming[#upcoming + 1] = {
        hour = entry.hour, temperature = entry.temperature, icon = entry.icon, rain = entry.rain,
        tomorrow = day_number(day) > today_n,
      }
    end
  end

  local days, current_day = json.array(), nil
  for i, stamp in ipairs(daily.time) do
    local code = daily.weather_code[i]
    local m = moon(stamp)
    local day = {
      date = stamp,
      offset = day_number(stamp) - today_n,
      weekday = weekday(stamp),
      icon = icon(code),
      description = describe(code),
      high = round(daily.temperature_2m_max[i]),
      low = round(daily.temperature_2m_min[i]),
      rain = round(daily.precipitation_probability_max[i]),
      rainMm = round(daily.precipitation_sum[i], 1),
      wind = round(daily.wind_speed_10m_max[i]),
      gusts = round(daily.wind_gusts_10m_max[i]),
      windDir = round(daily.wind_direction_10m_dominant[i]),
      uv = round(daily.uv_index_max[i], 1),
      sunrise = hhmm(daily.sunrise[i]),
      sunset = hhmm(daily.sunset[i]),
      moon = round(m, 3),
      moonName = moon_name(m),
      hours = hours_by_day[stamp] or json.array(),
    }
    days[#days + 1] = day
    if day.offset == 0 then current_day = day end
  end
  current_day = current_day or days[1]
  local is_day = v(now.is_day) == 1

  return {
    available = true,
    place = name,
    region = region,
    temperature = round(now.temperature_2m),
    feelsLike = round(now.apparent_temperature),
    description = describe(now.weather_code),
    icon = icon(now.weather_code, is_day),
    isDay = is_day,
    humidity = round(now.relative_humidity_2m),
    wind = round(now.wind_speed_10m),
    windDir = round(now.wind_direction_10m),
    gusts = round(now.wind_gusts_10m),
    pressure = round(now.pressure_msl),
    uv = round(now.uv_index, 1),
    visibility = round((v(now.visibility) or 0) / 1000, 1),
    cloud = round(now.cloud_cover),
    precipitation = round(now.precipitation, 1),
    low = current_day.low,
    high = current_day.high,
    sunrise = current_day.sunrise,
    sunset = current_day.sunset,
    moon = current_day.moon,
    moonName = current_day.moonName,
    air = air(air_pipe),
    updated = os.date("%H:%M"),
    hourly = upcoming,
    days = days,
  }
end

-- every argument is part of the place, so callers need not quote it
local words = {}
for _, a in ipairs(arg) do
  if a == "--fahrenheit" then UNIT = "fahrenheit" else words[#words + 1] = a end
end
local place = trim(table.concat(words, " "))
local ok, result = pcall(report, place)
if ok then
  print(json.encode(result))
elseif result == PLACE_NOT_FOUND then
  io.stderr:write("weather: no place called " .. place .. "\n")
  print(json.encode({ available = false, reason = "place" }))
else
  io.stderr:write("weather failed: " .. tostring(result) .. "\n")
  print(json.encode({ available = false }))
end
