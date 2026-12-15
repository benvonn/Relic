#include <filesystem>
#include <iostream>
#include <fstream>
#include <string>
#include <unordered_map>
#include "obj_storage.hpp"

namespace fs = std::filesystem;

void init(const fs ::path& currentDir) {
    fs::path objectsDir = currentDir / ".reliquary" / "objects";
    fs:: create_directories(objectsDir);

    std::ofstream outFile(objectsDir / ".ignore");

    if (outFile.is_open()){
        outFile << "main\n";
        outFile << ".vscode\n";
        outFile << ".reliquary\n";
    }
    
    std::cout << "Syncing directory :: " << currentDir << "\n";

}

int main() {
    fs::path USER_DIRECTORY = fs::current_path();
    
    init(USER_DIRECTORY);

    fs::path objectsDir = USER_DIRECTORY / ".reliquary" / "objects";
    fs::path ignoreFilePath = objectsDir / ".ignore";
    std:: ifstream inFile(ignoreFilePath);
    
    if (!inFile.is_open()){
        std::cerr << "ERROR: Could not open file\n";
        return 1;
    }
    std::unordered_map<std::string, int> ignore;
    std::string line;

    while (std::getline(inFile, line)){
        if(!line.empty()){
            ignore[line]++;
        }
    }
        DirectorySnapshot snapshot;
    for (const auto& entry : fs::recursive_directory_iterator(USER_DIRECTORY)) {
        if (!entry.is_regular_file()) continue;

        fs::path relPath = fs::relative(entry.path(), USER_DIRECTORY);
        
        std::string topLevel = relPath.begin()->string();
        if (ignore.count(topLevel)) continue;

        snapshot[relPath.generic_string()] = filemetadata{
            entry.file_size(),
            entry.last_write_time()
        };
    }
    
    try {
        fs::path blobPath = objectsDir / "snapshot.blob";
        objStorage::saveSnapshot(blobPath, snapshot);
        std::cout << "Saved snapshot to: " << blobPath << "\n";
    } catch (const std::exception& e) {
        std::cerr << "Failed to save blob: " << e.what() << "\n";
        return 1;
    }

    for (const auto& [key, value] : ignore){
        std::cout << key << ": " << value << "\n ";
    }





    return 0;
}