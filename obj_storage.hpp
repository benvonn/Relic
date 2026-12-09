#pragma once

#include <filesystem>
#include <unordered_map>
#include <string>
#include <cstdint>

namespace fs = std::filesystem;

struct filemetadata
{
    uintmax_t size;
    fs::file_time_type last_write_time;
};
using DirectorySnapshot = std::unordered_map<std::string, filemetadata>;

namespace objStorage{
    void saveSnapshot(const fs::path& filepath, const DirectorySnapshot& snapshot);
    DirectorySnapshot loadSnapshot(const fs::path& filepath);
}