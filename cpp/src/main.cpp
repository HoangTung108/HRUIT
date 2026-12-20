#include <iostream>
#include <string_view>

int main(int argc, char** argv) {
    std::cout << "hruit C++ app pipeline";
    if (argc > 1) std::cout << ": " << std::string_view(argv[1]);
    std::cout << '\n';
    return 0;
}
