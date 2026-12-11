#include <algorithm>
#include <fstream>
#include <map>
#include <print>
#include <ranges>
#include <string>
#include <vector>

using Grid = std::vector<std::string>;

void rollNorth(Grid &grid) {
    for (size_t r = 1; r < grid.size(); ++r) {
        for (size_t c = 0; c < grid[0].size(); ++c) {
            for (size_t rr = r;
                 rr > 0 && grid[rr][c] == 'O' && grid[rr - 1][c] == '.'; --rr) {
                std::swap(grid[rr][c], grid[rr - 1][c]);
            }
        }
    }
}

Grid rotate(const Grid &grid) {
    Grid rotated(grid[0].size(), std::string(grid.size(), '.'));
    for (size_t r = 0; r < grid.size(); ++r) {
        for (size_t c = 0; c < grid[0].size(); ++c) {
            rotated[c][grid.size() - 1 - r] = grid[r][c];
        }
    }
    return rotated;
}

long totalLoad(const Grid &grid) {
    long load = 0;
    for (const auto &[r, row] : std::views::enumerate(grid)) {
        load += (std::ssize(grid) - r) * std::ranges::count(row, 'O');
    }
    return load;
}

int main() {
    std::ifstream file("input.txt");
    auto grid =
        std::views::istream<std::string>(file) | std::ranges::to<Grid>();

    Grid tilted = grid;
    rollNorth(tilted);
    std::println("{}", totalLoad(tilted));

    constexpr int cycles = 1'000'000'000;
    std::map<Grid, int> seen;
    for (int i = 1; i <= cycles; ++i) {
        for (int k = 0; k < 4; ++k) {
            rollNorth(grid);
            grid = rotate(grid);
        }
        if (auto [it, inserted] = seen.try_emplace(grid, i);
            !inserted && (cycles - i) % (i - it->second) == 0) {
            break;
        }
    }
    std::println("{}", totalLoad(grid));
    return 0;
}
