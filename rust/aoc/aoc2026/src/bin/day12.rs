use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

type Door = (char, usize); // (side, offset)
type Graph = Vec<Vec<(usize, u64)>>;
type Grid = Vec<Vec<char>>; // map of room contents
type Key = (usize, usize, Door); // (row, col, door)
type Schematic = HashMap<char, Room>;
type Table = HashMap<(Door, Door), u64>; // (from, to) -> cost

// STRUCTS ---------------------------------
struct Room {
    pub recursive: Grid,
    pub mundane: Grid,
}

// helpers ---------------------------------
fn parse(input: &str) -> Schematic {
    let mut lines = input.lines().map(str::trim).filter(|l| !l.is_empty());
    let mut rooms = HashMap::new();

    while let Some(header) = lines.next() {
        let name = header
            .strip_prefix("Room \"")
            .and_then(|rest| rest.chars().next())
            .expect("expected a room header");

        // The grids are square, so the first row tells us the size.
        let first: Vec<char> = lines.next().expect("missing grid").chars().collect();
        let size = first.len();

        let mut recursive = vec![first];
        recursive.extend(lines.by_ref().take(size - 1).map(|l| l.chars().collect()));
        let mundane = lines
            .by_ref()
            .take(size)
            .map(|l| l.chars().collect())
            .collect();

        rooms.insert(name, Room { recursive, mundane });
    }
    rooms
}

fn mundane_graph(grid: &Grid) -> Graph {
    let n = grid.len();
    let mut graph = vec![Vec::new(); n * n];
    for r in 0..n {
        for c in 0..n {
            if grid[r][c] == '#' {
                continue;
            }
            // wrapping_sub turns -1 into a huge number, which fails the bounds check
            for (nr, nc) in [
                (r.wrapping_sub(1), c),
                (r + 1, c),
                (r, c.wrapping_sub(1)),
                (r, c + 1),
            ] {
                if nr < n && nc < n && grid[nr][nc] != '#' {
                    graph[r * n + c].push((nr * n + nc, 1));
                }
            }
        }
    }
    graph
}

fn recursive_graph(diagram: &Grid, prev: &HashMap<char, Table>) -> (Graph, HashMap<Key, usize>) {
    let mut ids: HashMap<Key, usize> = HashMap::new();
    let mut graph: Graph = Vec::new();

    // Look up a door's number, creating it if it's new
    let mut id = |key: Key, graph: &mut Graph| {
        *ids.entry(key).or_insert_with(|| {
            graph.push(Vec::new());
            graph.len() - 1
        })
    };

    // Inside edges: copy each child's table into its cell
    for (r, row) in diagram.iter().enumerate() {
        for (c, name) in row.iter().enumerate() {
            for (&(a, b), &cost) in &prev[name] {
                let from = id((r, c, a), &mut graph);
                let to = id((r, c, b), &mut graph);
                graph[from].push((to, cost));
            }
        }
    }

    // Crossing edges: join touching doors
    for (&(r, c, (side, off)), &from) in &ids {
        let neighbor = match side {
            'N' => (r.wrapping_sub(1), c, ('S', off)),
            'S' => (r + 1, c, ('N', off)),
            'W' => (r, c.wrapping_sub(1), ('E', off)),
            _ => (r, c + 1, ('W', off)),
        };
        if let Some(&to) = ids.get(&neighbor) {
            graph[from].push((to, 1));
        }
    }
    (graph, ids)
}

fn dijkstra(graph: &Graph, start: usize) -> Vec<Option<u64>> {
    let mut dist = vec![None; graph.len()];
    let mut heap = BinaryHeap::from([Reverse((0, start))]);
    dist[start] = Some(0);

    while let Some(Reverse((d, node))) = heap.pop() {
        if Some(d) > dist[node] {
            continue;
        } // stale entry
        for &(next, weight) in &graph[node] {
            let new_d = d + weight;
            if dist[next].map_or(true, |old| new_d < old) {
                dist[next] = Some(new_d);
                heap.push(Reverse((new_d, next)));
            }
        }
    }
    dist
}

// doors = (door, node number in graph)
fn door_costs(graph: &Graph, doors: &[(Door, usize)]) -> Table {
    let mut table = Table::new();
    for &(a, start) in doors {
        let dist = dijkstra(graph, start);
        for &(b, end) in doors {
            if a != b {
                if let Some(cost) = dist[end] {
                    table.insert((a, b), cost);
                }
            }
        }
    }
    table
}

fn mundane_doors(n: usize) -> [(Door, usize); 4] {
    let m = n / 2;
    [
        (('N', m), m),
        (('S', m), (n - 1) * n + m),
        (('W', m), m * n),
        (('E', m), m * n + n - 1),
    ]
}

// n = rooms per side of the diagram, width = cells per side of one child
fn outer_doors(ids: &HashMap<Key, usize>, n: usize, width: usize) -> Vec<(Door, usize)> {
    let mut doors = Vec::new();
    for (&(r, c, (side, off)), &node) in ids {
        let (on_edge, position) = match side {
            'N' => (r == 0, c),
            'S' => (r == n - 1, c),
            'W' => (c == 0, r),
            _ => (c == n - 1, r),
        };
        if on_edge {
            doors.push(((side, position * width + off), node));
        }
    }
    doors
}

// Solution scaffolding ---------------------------------

fn part1(rooms: &Schematic) -> usize {
    /*
        each door is a node in a graph
        the cost of getting from one door to another is the edge weight

        for each mundane room
        find the distance from each door to the other doors
        store these in the cache

        repeat 9 times
        for each recursive room
        place each child's cached edges according to the template
        connect touching doors with weight 1
        from each outer door, find the distance to the other outer doors
        store these in the next cache
        replace the cache with the next cache

        answer is the cheapest west to east entry for room T
    */
    let mut cache: HashMap<char, Table> = HashMap::new();
    for (&name, room) in rooms {
        let graph = mundane_graph(&room.mundane);
        let doors = mundane_doors(room.mundane.len());
        cache.insert(name, door_costs(&graph, &doors));
    }
    let n = rooms[&'T'].recursive.len(); // child rooms per side
    let mut width = rooms[&'T'].mundane.len(); // cells per side of a child

    for _ in 0..9 {
        let mut next: HashMap<char, Table> = HashMap::new();

        for (&name, room) in rooms {
            let (graph, ids) = recursive_graph(&room.recursive, &cache);
            let doors = outer_doors(&ids, n, width);
            next.insert(name, door_costs(&graph, &doors));
        }

        cache = next;
        width *= n;
    }

    cache[&'T']
        .iter()
        .filter(|((from, to), _)| from.0 == 'W' && to.0 == 'E')
        .map(|(_, &cost)| cost)
        .min()
        .unwrap() as usize
}

fn main() {
    let file: &str = include_str!(concat!(env!("AOC_INPUT_DIR"), "/2026/day12.txt"));
    let rooms = parse(&file);
    println!("{:?}", part1(&rooms));
}

// Tests ---------------------------------
#[cfg(test)]
mod tests {
    use super::*;
    const INPUT_DIR: &str = env!("AOC_INPUT_DIR");

    fn read_file(name: &str) -> String {
        std::fs::read_to_string(format!("{INPUT_DIR}/2026/{name}"))
            .unwrap_or_else(|e| panic!("could not read {name}: {e}"))
    }

    #[test]
    fn test_part1() {
        let file = read_file("day12_example.txt");
        let rooms = parse(&file);
        assert_eq!(part1(&rooms), 19472200);
    }
}
