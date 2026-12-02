local function volcar()
  local scripts = {}
  for _, s in ipairs(vim.fn.getscriptinfo()) do
    scripts[s.sid] = s.name
  end
  local mapeos = {}
  for _, modo in ipairs({ 'n', 'v', 'i' }) do
    for _, m in ipairs(vim.api.nvim_get_keymap(modo)) do
      table.insert(mapeos, {
        modo = modo,
        lhs = m.lhs,
        desc = m.desc or '',
        nop = (m.rhs == nil or m.rhs == '') and m.callback == nil,
        origen = scripts[m.sid] or '',
      })
    end
  end
  local salida = vim.json.encode({
    lider = vim.g.mapleader or '\\',
    config = vim.fn.stdpath('config'),
    mapeos = mapeos,
  })
  io.stdout:write('<<<MASCOTA' .. salida .. 'MASCOTA>>>\n')
end
vim.api.nvim_create_autocmd('VimEnter', {
  once = true,
  callback = function()
    vim.schedule(function()
      if not vim.g.did_very_lazy then
        pcall(vim.api.nvim_exec_autocmds, 'User', { pattern = 'VeryLazy', modeline = false })
      end
      vim.schedule(function()
        local bien, fallo = pcall(volcar)
        if not bien then
          io.stderr:write('MASCOTA-ERROR ' .. tostring(fallo) .. '\n')
        end
        vim.cmd('qa!')
      end)
    end)
  end,
})
