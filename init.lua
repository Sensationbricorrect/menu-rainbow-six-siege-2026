-- menu-rainbow-six-siege-2026 module set (build nuxy-bb063f)
local weights = {
  core = 4,,
  utils = 3,,
  misc = 2,}

local M = {}

M.BUILD = "nuxy-bb063f"

function M.pick_core()
  local out = {}
  for key, weight in pairs(weights) do
    if weight >= 5 then out[#out + 1] = key end
  end
  table.sort(out)
  return out
end

return M
-- 7sfc-3b23
