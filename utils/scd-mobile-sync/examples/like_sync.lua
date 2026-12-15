local BOOTSTRAP_URL = "https://api-mobile.soundcloud.com/robots.txt"
local LIKE_CREATE_URL = "https://api-mobile.soundcloud.com/likes/tracks/create"
local LIKE_DELETE_URL = "https://api-mobile.soundcloud.com/likes/tracks/delete"
local SUPPORTED_ACTIONS = { "like_track", "unlike_track" }
local BATCH_SIZE = 20

function describe(ctx)
  local sync = ctx.sync
  local by_action = sync and sync.pending_by_action
  local pending_likes = 0
  if type(by_action) == "table" then
    if type(by_action.like_track) == "number" then
      pending_likes = pending_likes + by_action.like_track
    end
    if type(by_action.unlike_track) == "number" then
      pending_likes = pending_likes + by_action.unlike_track
    end
  end
  local linked = sync and sync.mobile_linked == true
  return {
    should_prompt = linked and pending_likes >= 1,
    supported_actions = SUPPORTED_ACTIONS,
    batch_size = BATCH_SIZE,
    cooldown_sec = 900,
    title_key = "sync.mobileCheck.title",
    prompt_key = "sync.mobileCheck.prompt",
    width = 520,
    height = 680,
  }
end

local function extract_challenge_url(body)
  if type(body) ~= "string" or #body == 0 then
    return nil
  end
  local ok, parsed = pcall(json_decode, body)
  if not ok or type(parsed) ~= "table" then
    return nil
  end
  if type(parsed.url) == "string" and #parsed.url > 0 then
    return parsed.url
  end
  return nil
end

local function endpoint_for_action(action_type)
  if action_type == "unlike_track" then
    return LIKE_DELETE_URL
  end
  if action_type == "like_track" then
    return LIKE_CREATE_URL
  end
  return nil
end

local function send_like_action(auth, action_type, track_urn)
  local base = endpoint_for_action(action_type)
  if not base then
    return { status = 0, headers = {}, body = "", error = "unsupported_action" }
  end
  local url = base .. "?client_id=" .. urlencode(auth.client_id)
  local body = json_encode({
    likes = { { target_urn = track_urn } },
  })
  return wv.fetch({
    method = "POST",
    url = url,
    headers = {
      ["authorization"] = "OAuth " .. auth.access_token,
      ["udid"] = auth.device_id,
      ["app-version"] = auth.app_version,
      ["accept"] = "application/json; charset=utf-8",
      ["content-type"] = "application/json; charset=utf-8",
    },
    body = body,
    timeout_ms = 20000,
  })
end

local function open_bootstrap(is_open, visible)
  local load_rule = { on_load = "finished" }
  if not is_open then
    local res = wv.open({
      url = BOOTSTRAP_URL,
      title = "SoundCloud",
      width = 520,
      height = 680,
      visible = visible,
      close_on = load_rule,
    })
    if not res.ok then
      return false, res.error
    end
  else
    local res = wv.navigate(BOOTSTRAP_URL, load_rule)
    if not res.ok then
      return false, res.error
    end
  end
  local ev = wv.wait_event({ close_on = load_rule, timeout_ms = 20000 })
  if ev.reason == "user_closed" then
    return false, "user_closed"
  end
  return true, nil
end

local function handle_challenge(challenge_url)
  local parsed = url_parse(challenge_url)
  local leave_hosts = {}
  if type(parsed) == "table" and type(parsed.host) == "string" and #parsed.host > 0 then
    leave_hosts = { parsed.host }
  end
  local target_parsed = url_parse(LIKE_CREATE_URL)
  local cookie_domain = type(target_parsed) == "table" and target_parsed.host or nil
  local rule = {
    url_leaves_hosts = leave_hosts,
    post_message = {
      origin_hosts = leave_hosts,
      require_keys = { "cookie" },
      apply_cookie_field = "cookie",
      cookie_domain = cookie_domain,
    },
    manual_done = true,
    on_user_close = "cancel",
  }
  ui.progress({
    phase = "waiting_user",
    allow_manual_done = true,
    message_key = "sync.mobileCheck.waiting",
  })
  local nav = wv.navigate(challenge_url, rule)
  if not nav.ok then
    return false, nav.error
  end
  local ev = wv.wait_event({ close_on = rule, timeout_ms = 240000 })
  ui.progress({
    phase = "syncing",
    allow_manual_done = false,
  })
  if ev.reason == "user_closed" or ev.reason == "timeout" then
    return false, ev.reason
  end
  return open_bootstrap(true, true)
end

function run(ctx)
  local interactive = ctx.interactive ~= false
  local total_synced = 0
  local total_failed = 0
  local window_open = false

  while true do
    local batch = backend.claim({
      actions = SUPPORTED_ACTIONS,
      limit = BATCH_SIZE,
    })
    if type(batch) ~= "table" or type(batch.error) == "string" then
      return {
        status = "error",
        synced = total_synced,
        failed = total_failed,
        detail = type(batch) == "table" and batch.error or "claim_failed",
      }
    end
    local items = batch.items
    local auth = batch.auth
    local lease_id = batch.lease_id
    if type(items) ~= "table" or #items == 0 or type(auth) ~= "table" or type(lease_id) ~= "string" then
      break
    end

    if not window_open then
      local ok, err = open_bootstrap(false, interactive)
      if not ok then
        return {
          status = err == "user_closed" and "cancelled" or "error",
          synced = total_synced,
          failed = total_failed,
          detail = err,
        }
      end
      window_open = true
    end

    ui.progress({
      phase = "syncing",
      pending = #items,
      synced = total_synced,
      failed = total_failed,
    })

    for i = 1, #items do
      local item = items[i]
      local res = send_like_action(auth, item.action_type, item.target_urn)
      if res.status == 403 then
        local challenge_url = extract_challenge_url(res.body)
        if challenge_url then
          if not interactive then
            wv.close()
            return {
              status = "challenge_required",
              synced = total_synced,
              failed = total_failed,
              detail = "challenge_required",
            }
          end
          local ok, err = handle_challenge(challenge_url)
          if not ok then
            return {
              status = err == "user_closed" and "cancelled" or "error",
              synced = total_synced,
              failed = total_failed,
              detail = err,
            }
          end
          res = send_like_action(auth, item.action_type, item.target_urn)
        end
      end

      local ack_status = "failed"
      if res.status >= 200 and res.status < 300 then
        ack_status = "written"
        total_synced = total_synced + 1
      elseif res.status == 404 then
        ack_status = "target_missing"
        total_synced = total_synced + 1
      elseif res.status == 401 then
        ack_status = "unauthorized"
        total_failed = total_failed + 1
      elseif res.status == 0 then
        ack_status = "deferred"
        total_failed = total_failed + 1
      else
        total_failed = total_failed + 1
      end

      local detail = res.error
      if not detail and (res.status < 200 or res.status >= 300) and type(res.body) == "string" and #res.body > 0 then
        detail = string.sub(res.body, 1, 200)
      end

      backend.ack({
        lease_id = lease_id,
        results = {
          {
            id = item.id,
            generation = item.generation,
            status = ack_status,
            code = res.status > 0 and res.status or nil,
            detail = detail,
          },
        },
      })

      ui.progress({
        phase = "syncing",
        pending = #items - i,
        synced = total_synced,
        failed = total_failed,
      })

      if ack_status == "unauthorized" or ack_status == "deferred" then
        wv.close()
        return {
          status = "error",
          synced = total_synced,
          failed = total_failed,
          detail = ack_status,
        }
      end
      if i < #items then
        sleep(250)
      end
    end
  end

  wv.close()
  return {
    status = "done",
    synced = total_synced,
    failed = total_failed,
  }
end
