-- SPDX-License-Identifier: GPL-3.0-or-later
-- G13Health feeds the g13pad health meter from Deep Rock Galactic: Rogue Core (UE4SS Lua).
--
-- Writes one line to the meter's feed file, ~/.local/state/g13map/health on the host
-- (see docs/health-meter.md in g13pad):
--   HEALTH/BASE shield ARMOR/MAXARMOR ttl 15   with a local Reclaimer (0 health = down)
--   wait ttl 15                              without one (menu, loading, spectating)
-- BASE is MaxHealth, including run upgrades. Health beyond BASE shows as blue on the G13.
-- The second pair carries armor and its current maximum.
-- When available, regen HEALTH_TARGET/MAXHEALTH ARMOR_TARGET/MAXARMOR precedes ttl.
--
-- Construction events feed a candidate list, so steady-state polling needs only cheap
-- reads. Everything that touches UObjects runs on the game thread.

local config = {
	-- The feed file as the game sees it, e.g. "Z:\\home\\me\\.local\\state\\g13map\\health".
	-- nil: the first of G13MAP_FEED in the environment (a Steam launch option can set it),
	-- feed.txt beside this mod (install.sh writes it), then the state-directory path
	-- through Z:. Wine can hide HOME and XDG_* from the Windows environment, so the
	-- fallback also checks WINE_HOST_HOME and WINEHOMEDIR.
	feed = nil,
	poll_ms = 200, -- how often health is read
	heartbeat_s = 5, -- rewrite the line even without a change, to keep the ttl alive
	ttl_s = 15, -- the line expires without a rewrite: a closed game is a meter gone
	base_max_health = nil, -- the 100% point; nil = MaxHealth
	debug = false, -- print every write to UE4SS.log
}

-- ------------------------------------------------------------------ the feed file
-- The directory this script was loaded from, ending in its separator; nil when unknown.
local function scriptDir()
	local info = debug and debug.getinfo and debug.getinfo(1, "S")
	local src = info and info.source
	if type(src) ~= "string" then
		return nil
	end
	return src:match("^@(.*[\\/])")
end

-- The one non-blank line of feed.txt in the mod's folder (G13Health/feed.txt), or nil.
local function sidecarFeed()
	local dir = scriptDir()
	if not dir then
		return nil
	end
	local f = io.open(dir .. ".." .. dir:sub(-1) .. "feed.txt", "r")
	if not f then
		return nil
	end
	local text = f:read("a") or ""
	f:close()
	local path = text:match("^%s*(.-)%s*$")
	return path ~= "" and path or nil
end

-- The path and where it came from; nil, reason without one.
local function feedPath()
	if config.feed then
		return config.feed, "config"
	end
	local env = os.getenv("G13MAP_FEED")
	if env and env ~= "" then
		return env, "G13MAP_FEED"
	end
	local sidecar = sidecarFeed()
	if sidecar then
		return sidecar, "feed.txt"
	end
	-- Steam's container gives the game a private /run/user; the home directory is
	-- shared, so the feed goes to the meter's state-directory file. Wine builds that
	-- hide HOME still name the host home: WINE_HOST_HOME as a Unix path, WINEHOMEDIR as
	-- an NT path (\??\Z:\home\me, or \??\unix\home\me on older builds).
	local dir, source = os.getenv("XDG_STATE_HOME"), "XDG_STATE_HOME"
	if not (dir and dir:sub(1, 1) == "/") then
		dir, source = nil, nil
		local home = os.getenv("HOME")
		if home and home:sub(1, 1) == "/" then
			dir, source = home .. "/.local/state", "HOME"
		end
	end
	if not dir then
		local home = os.getenv("WINE_HOST_HOME")
		if home and home:sub(1, 1) == "/" then
			dir, source = home .. "/.local/state", "WINE_HOST_HOME"
		end
	end
	if dir then
		return "Z:" .. dir:gsub("/", "\\") .. "\\g13map\\health", source
	end
	local nt = os.getenv("WINEHOMEDIR") or ""
	local home = nt:match("^\\%?%?\\unix(\\.+)$")
	if home then
		return "Z:" .. home .. "\\.local\\state\\g13map\\health", "WINEHOMEDIR"
	end
	home = nt:match("^\\%?%?\\(%a:\\.*)$")
	if home then
		return home .. "\\.local\\state\\g13map\\health", "WINEHOMEDIR"
	end
	return nil, "no feed.txt beside the mod and no host home in the environment: run contrib/rogue-core-health/install.sh, or set config.feed"
end

local feed, feedSource = feedPath()
local warned = false
local function writeFeed(line)
	if not feed then
		if not warned then
			print(string.format("[G13Health] nowhere to write: %s\n", feedSource))
			warned = true
		end
		return false
	end
	local f, err = io.open(feed, "w")
	if not f then
		if not warned then
			print(string.format("[G13Health] cannot write %s: %s\n", feed, tostring(err)))
			warned = true
		end
		return false
	end
	f:write(line, "\n")
	f:close()
	if config.debug then
		local summary = line:gsub(" shield ", " armor ")
		print(string.format("[G13Health] %s\n", summary))
	end
	return true
end

if not LoopInGameThreadWithDelay then
	print("[G13Health] not started: needs UE4SS 4.0, or a 3.0.1 beta that has LoopInGameThreadWithDelay\n")
	return
end

-- ------------------------------------------------------------ pawn tracking (events)
local cachedPawn = nil
local candidates = {}

local function noteCandidate(obj)
	candidates[#candidates + 1] = obj
	if #candidates > 16 then
		table.remove(candidates, 1)
	end
end

local eventsOk = pcall(function()
	NotifyOnNewObject("/Script/RogueCore.PlayerCharacter", noteCandidate)
end)

-- Later, because this script loads on another thread than the game's: the two must not
-- be inside this Lua state at once.
ExecuteInGameThreadWithDelay(1000, function()
	local all = FindAllOf("PlayerCharacter")
	if all then
		for _, p in ipairs(all) do
			noteCandidate(p)
		end
	end
end)

local function getMyPawn()
	if cachedPawn then
		local ok, good = pcall(function()
			return cachedPawn:IsValid() and cachedPawn:IsLocallyControlled()
		end)
		if ok and good then
			return cachedPawn
		end
		cachedPawn = nil
	end
	for i = #candidates, 1, -1 do
		local c = candidates[i]
		local okV, valid = pcall(function()
			return c:IsValid()
		end)
		if not okV or not valid then
			table.remove(candidates, i)
		else
			local okL, loc = pcall(function()
				return c:IsLocallyControlled()
			end)
			if okL and loc then
				cachedPawn = c
				return c
			end
		end
	end
	return nil
end

local pawnlessTicks = 0
local function getMyPawnByScan()
	local all = FindAllOf("PlayerCharacter")
	if all then
		for _, p in ipairs(all) do
			local ok, loc = pcall(function()
				return p:IsLocallyControlled()
			end)
			if ok and loc and p:IsValid() then
				cachedPawn = p
				return p
			end
		end
	end
	return nil
end

-- ------------------------------------------------------------------ the reading
local reported = false
local lastBase = nil

-- Read the local component. Temporary health and regen targets are optional.
local function readHealth(pawn)
	local ok, r = pcall(function()
		local hc = pawn.HealthComponent
		if not hc or not hc:IsValid() then
			return nil
		end
		local tempOk, temporaryHealth = pcall(function()
			return hc.TemporaryHealth
		end)
		local healthRegenOk, healthRegenTarget = pcall(function()
			return hc.HealthRegenTarget
		end)
		local armorRegenOk, armorRegenTarget = pcall(function()
			return hc:GetTargetArmor()
		end)
		-- TODO(Claude): validate live whether GetHealth() includes TemporaryHealth
		-- and add the temporary pool here if it is separate.
		local health = hc:GetHealth()
		return {
			health = health,
			max = hc.MaxHealth,
			temporaryHealth = tempOk and type(temporaryHealth) == "number" and temporaryHealth or nil,
			armor = hc:GetArmor(),
			maxArmor = hc:GetMaxArmor(),
			healthRegenTarget = healthRegenOk and healthRegenTarget or nil,
			armorRegenTarget = armorRegenOk and armorRegenTarget or nil,
			dead = hc:IsDead(),
		}
	end)
	if ok and r and type(r.health) == "number" then
		return r
	end
	return nil
end

local function line(pawn)
	if not pawn then
		return string.format("wait ttl %d", config.ttl_s)
	end
	local r = readHealth(pawn)
	if not r then
		return string.format("wait ttl %d", config.ttl_s)
	end
	local base = config.base_max_health or r.max
	if base and base > 0 and base ~= lastBase then
		lastBase = base
		print(string.format("[G13Health] 100%% point: %.1f\n", base))
	end
	if not reported then
		reported = true
		print(string.format(
			"[G13Health] first reading: health %.1f, MaxHealth %.1f, temporary health %s, armor %.1f of %.1f\n",
			r.health, r.max or -1, r.temporaryHealth and string.format("%.1f", r.temporaryHealth) or "unavailable",
			r.armor or -1, r.maxArmor or -1))
	end
	if not base or base <= 0 then
		return string.format("wait ttl %d", config.ttl_s)
	end
	local health = (r.dead or r.health <= 0) and 0 or r.health
	local maxArmor = (r.maxArmor and r.maxArmor > 0) and r.maxArmor or 1
	local armor = r.armor or 0
	if armor < 0 then
		armor = 0
	end
	local regen = ""
	local hrt, atgt = r.healthRegenTarget, r.armorRegenTarget
	if type(hrt) == "number" and hrt >= 0 and hrt < math.huge
		and type(atgt) == "number" and atgt >= 0 and atgt < math.huge
		and r.max and r.max > 0 and r.max < math.huge
		and r.maxArmor and r.maxArmor > 0 and r.maxArmor < math.huge then
		regen = string.format(" regen %.1f/%.1f %.1f/%.1f", hrt, r.max, atgt, r.maxArmor)
	end
	return string.format("%.1f/%.1f shield %.1f/%.1f%s ttl %d", health, base, armor, maxArmor, regen, config.ttl_s)
end

-- --------------------------------------------------------------------- the loop
local lastLine = nil
local lastWrite = 0
-- Not LoopAsync, not even around ExecuteInGameThread: UE4SS runs it on a thread of its own
-- without a lock, while the game's may be inside this Lua state, and the game crashes.
LoopInGameThreadWithDelay(config.poll_ms, function()
	local pawn = getMyPawn()
	if not pawn then
		pawnlessTicks = pawnlessTicks + 1
		-- events missing or quiet for 15 s: one scan per 5 s is allowed
		if (not eventsOk or pawnlessTicks >= 75) and pawnlessTicks % 25 == 0 then
			pawn = getMyPawnByScan()
		end
	else
		pawnlessTicks = 0
	end
	local l = line(pawn)
	local now = os.time()
	if l ~= lastLine or now - lastWrite >= config.heartbeat_s then
		if writeFeed(l) then
			lastLine = l
			lastWrite = now
		end
	end
end)

print(string.format("[G13Health] loaded; feed %s (%s), poll %d ms, ttl %d s (pawn events: %s)\n",
	tostring(feed), feedSource, config.poll_ms, config.ttl_s, eventsOk and "ok" or "unavailable, scan fallback"))
