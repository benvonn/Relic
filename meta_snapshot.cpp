#include "obj_storage.hpp"
#include <zlib.h> // Must link with -lz

#include <fstream>
#include <vector>
#include <cstring>
#include <stdexcept>
#include <chrono>

namespace fs = std::filesystem;

namespace {
    std::vector<uint8_t> serializeSnapshot(const DirectorySnapshot& snapshot) {
        std::vector<uint8_t> buffer;
        auto appendBytes = [&](const void* data, size_t size) {
            const auto* ptr = static_cast<const uint8_t*>(data);
            buffer.insert(buffer.end(), ptr, ptr + size);
        };

        uint64_t count = snapshot.size();
        appendBytes(&count, sizeof(count));

        for (const auto& [relPath, meta] : snapshot) {
            uint64_t pathLen = relPath.size();
            appendBytes(&pathLen, sizeof(pathLen));
            appendBytes(relPath.data(), pathLen);

            uint64_t fileSize = static_cast<uint64_t>(meta.size);
            appendBytes(&fileSize, sizeof(fileSize));

            int64_t timeTicks = meta.last_write_time.time_since_epoch().count();
            appendBytes(&timeTicks, sizeof(timeTicks));
        }

        return buffer;
    }
}

namespace BlobStorage {

    void saveSnapshot(const fs::path& filepath, const DirectorySnapshot& snapshot) {
        if (filepath.has_parent_path()) {
            fs::create_directories(filepath.parent_path());
        }

        std::vector<uint8_t> rawData = serializeSnapshot(snapshot);
        uint64_t originalSize = rawData.size();

        uLongf compressedSize = compressBound(originalSize);
        std::vector<uint8_t> compressedData(compressedSize);

        if (compress(compressedData.data(), &compressedSize, rawData.data(), originalSize) != Z_OK) {
            throw std::runtime_error("zlib compression failed");
        }
        compressedData.resize(compressedSize);

        std::ofstream outFile(filepath, std::ios::binary);
        if (!outFile) {
            throw std::runtime_error("Failed to open blob for writing: " + filepath.string());
        }

        outFile.write(reinterpret_cast<const char*>(&originalSize), sizeof(originalSize));
        outFile.write(reinterpret_cast<const char*>(compressedData.data()), compressedData.size());
    }

    DirectorySnapshot loadSnapshot(const fs::path& filepath) {
        if (!fs::exists(filepath)) {
            throw std::runtime_error("Snapshot blob does not exist: " + filepath.string());
        }

        std::ifstream inFile(filepath, std::ios::binary);
        uint64_t originalSize = 0;
        inFile.read(reinterpret_cast<char*>(&originalSize), sizeof(originalSize));

        size_t compressedSize = fs::file_size(filepath) - sizeof(originalSize);
        std::vector<uint8_t> compressedData(compressedSize);
        inFile.read(reinterpret_cast<char*>(compressedData.data()), compressedSize);

        std::vector<uint8_t> rawData(originalSize);
        uLongf destLen = originalSize;
        if (uncompress(rawData.data(), &destLen, compressedData.data(), compressedSize) != Z_OK) {
            throw std::runtime_error("zlib decompression failed");
        }

        DirectorySnapshot snapshot;
        size_t offset = 0;
        auto readBytes = [&](void* dest, size_t size) {
            if (offset + size > rawData.size()) throw std::runtime_error("Corrupted snapshot blob");
            std::memcpy(dest, rawData.data() + offset, size);
            offset += size;
        };

        uint64_t count = 0;
        readBytes(&count, sizeof(count));
        snapshot.reserve(count);

        for (uint64_t i = 0; i < count; ++i) {
            uint64_t pathLen = 0;
            readBytes(&pathLen, sizeof(pathLen));
            std::string relPath(pathLen, '\0');
            readBytes(relPath.data(), pathLen);

            uint64_t fileSize = 0;
            readBytes(&fileSize, sizeof(fileSize));

            int64_t timeTicks = 0;
            readBytes(&timeTicks, sizeof(timeTicks));
            fs::file_time_type modTime{fs::file_time_type::duration{timeTicks}};

            snapshot.emplace(std::move(relPath), filemetadata{fileSize, modTime});
        }

        return snapshot;
    }

}
