-- An output handler for busted: prints what its plain-text one does, and writes
-- the tests and how they ended to the file FOXGARDEN_BUSTED_REPORT names.
-- Handed over on the command line as one line (see busted_report.rs): comments
-- on lines of their own, no double quotes, and no statement that needs a line
-- break to end it.
package.preload['busted.outputHandlers.foxgarden'] = function()
  return function(options)
    local busted = require 'busted'
    local handler = require 'busted.outputHandlers.plainTerminal'(options)
    local path = os.getenv('FOXGARDEN_BUSTED_REPORT')
    local tests, problems = {}, {}

    local function quoted(value)
      local text = tostring(value):gsub('[%c\34\\]', function(char)
        return string.format('\\u%04x', char:byte())
      end)
      return '\34' .. text .. '\34'
    end

    local function file_of(element)
      while element and element.descriptor ~= 'file' do
        element = busted.parent(element)
      end
      return element and element.name or ''
    end

    local function where(trace)
      if type(trace) ~= 'table' or not trace.source then return '' end
      return trace.source:gsub('^@', '') .. ':' .. tostring(trace.currentline) .. ': '
    end

    local function add(element, status, message, trace)
      local detail = ''
      if status == 'failure' or status == 'error' then
        if type(message) == 'table' then
          local ok, text = pcall(function() return require('pl.pretty').write(message) end)
          message = ok and text or tostring(message)
        end
        detail = tostring(message) .. '\n' .. where(trace) .. '\n' .. where(element.trace)
      end
      tests[#tests + 1] = '{\34status\34:' .. quoted(status)
        .. ',\34test\34:' .. tostring(element.descriptor == 'it' or element.descriptor == 'pending')
        .. ',\34name\34:' .. quoted(handler.getFullName(element))
        .. ',\34file\34:' .. quoted(file_of(element))
        .. ',\34detail\34:' .. quoted(detail) .. '}'
    end

    local function problem(element, parent, message, trace)
      if element.descriptor == 'it' then
        problems[element] = { message, trace }
      else
        add(element, 'error', message, trace)
      end
      return nil, true
    end

    busted.subscribe({ 'suite', 'reset' }, function()
      tests, problems = {}, {}
      return nil, true
    end)
    busted.subscribe({ 'failure' }, problem)
    busted.subscribe({ 'error' }, problem)
    busted.subscribe({ 'test', 'end' }, function(element, parent, status)
      local found = problems[element] or {}
      add(element, status, found[1], found[2])
      return nil, true
    end)
    busted.subscribe({ 'exit' }, function()
      local file = path and io.open(path, 'wb')
      if file then
        file:write('[' .. table.concat(tests, ',') .. ']')
        file:close()
      end
      return nil, true
    end)
    return handler
  end
end
