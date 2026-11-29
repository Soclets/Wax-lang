-- The pandemic simulator's driver (D184), the host's side: it hands the script its three germs, then runs `run` as
-- the other drivers do, printing the whole answer, every day's counts, so that all of it is checked.
function germs()
    return {
        GERMS
    }
end

local argument, warmups, runs = ARGUMENT, WARMUPS, RUNS
local started = os.clock()
local result = run(argument)
local first = os.clock() - started
for _ = 1, warmups do
    run(argument)
end
local times = {}
for index = 1, runs do
    local before = os.clock()
    result = run(argument)
    times[index] = string.format("%.9f", os.clock() - before)
end
print("result " .. (string.gsub(result, "\n", "; ")))
print("first " .. string.format("%.9f", first))
print("times " .. table.concat(times, " "))
