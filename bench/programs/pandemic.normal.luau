-- The pandemic simulator (D184): a town of people, each with their own health and immune system, and a germ the host
-- hands over. Each day people move on a grid, the infected may pass the germ to people in nearby cells, the sick get
-- better or worse by their health, and immunity fades. The answer is each day's count of healthy, infected, recovered
-- and dead, per germ.

local PEOPLE = 10000
local SIDE = 100

-- The script's own random numbers, so every language plays the same epidemic: the "minimal standard" generator of
-- Park and Miller, whose numbers stay below 2^47 and so are exact in a double.
local seed = 1

local function randomWhole()
    seed = seed * 48271 % 2147483647
    return seed
end

local function randomFloat()
    return randomWhole() / 2147483647.0
end

local function makeTown()
    local people = {}
    for i = 1, PEOPLE do
        local health = 0.5 + 0.5 * randomFloat()
        local immunity = randomFloat()
        local age = randomWhole() % 90
        local x = randomWhole() % SIDE
        local y = randomWhole() % SIDE
        people[i] = { health = health, immunity = immunity, age = age, x = x, y = y, state = "healthy", days = 0 }
    end
    for i = 1, 10 do
        people[i].state = "infected"
        people[i].days = 1
    end
    return people
end

local function move(people)
    for _, person in ipairs(people) do
        if person.state ~= "dead" then
            local way = randomWhole() % 5
            if way == 1 and person.x > 0 then
                person.x = person.x - 1
            elseif way == 2 and person.x < SIDE - 1 then
                person.x = person.x + 1
            elseif way == 3 and person.y > 0 then
                person.y = person.y - 1
            elseif way == 4 and person.y < SIDE - 1 then
                person.y = person.y + 1
            end
        end
    end
end

local function placeOnGrid(people)
    local cells = {}
    for cell = 1, SIDE * SIDE do
        cells[cell] = {}
    end
    for i, person in ipairs(people) do
        if person.state ~= "dead" then
            local cell = cells[person.y * SIDE + person.x + 1]
            cell[#cell + 1] = i
        end
    end
    return cells
end

local function spread(people, cells, germ)
    for _, person in ipairs(people) do
        if person.state == "infected" and person.days >= 1 then
            for y = math.max(person.y - 1, 0), math.min(person.y + 1, SIDE - 1) do
                for x = math.max(person.x - 1, 0), math.min(person.x + 1, SIDE - 1) do
                    for _, j in ipairs(cells[y * SIDE + x + 1]) do
                        local other = people[j]
                        if other.state == "healthy" then
                            if randomFloat() < germ.catchiness * (1.0 - other.immunity) then
                                other.state = "infected"
                                other.days = 0
                            end
                        end
                    end
                end
            end
        end
    end
end

local function progress(people, germ)
    for _, person in ipairs(people) do
        if person.state == "infected" then
            if person.days >= germ.daysBeforeSymptoms then
                local risk = germ.deadliness * (1.0 - person.health) * person.age / 50.0
                local roll = randomFloat()
                if roll < risk then
                    person.state = "dead"
                elseif roll < risk + 0.05 + person.health * 0.2 then
                    person.state = "recovered"
                    person.days = germ.immunityDays
                else
                    person.days = person.days + 1
                    person.health = math.max(person.health - germ.deadliness * 0.25, 0.0)
                end
            else
                person.days = person.days + 1
            end
        elseif person.state == "recovered" then
            if person.days <= 1 then
                person.state = "healthy"
                person.days = 0
            else
                person.days = person.days - 1
            end
        end
    end
end

local function count(people)
    local healthy, infected, recovered, dead = 0, 0, 0, 0
    for _, person in ipairs(people) do
        if person.state == "healthy" then
            healthy = healthy + 1
        elseif person.state == "infected" then
            infected = infected + 1
        elseif person.state == "recovered" then
            recovered = recovered + 1
        else
            dead = dead + 1
        end
    end
    return healthy, infected, recovered, dead
end

function run(days)
    local lines = {}
    for _, germ in ipairs(germs()) do
        seed = 20261129
        local people = makeTown()
        for day = 1, days do
            move(people)
            local cells = placeOnGrid(people)
            spread(people, cells, germ)
            progress(people, germ)
            local healthy, infected, recovered, dead = count(people)
            lines[#lines + 1] = germ.name .. " " .. day .. " " .. healthy .. " " .. infected .. " " .. recovered .. " " .. dead .. "\n"
        end
    end
    return table.concat(lines)
end
