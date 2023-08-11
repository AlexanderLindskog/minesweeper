#include <cstdlib>
#include <iostream>

using namespace std;

class minefield {
    public:
        minefield(int height, int width);
        void get_mine(int i, int j);

};

minefield::minefield(int height, int width) {
    bool minefield::mines[height][width];
    for (int i = 0; i < height; i++) {
        for (int j = 0; j < width; j++) {
            minefield::mines[i][j] = true;
        }
    }
}

void minefield::get_mine(int i, int j) {
    cout << minefield::mines[i][j];
}


int main() {
    minefield mf = minefield(5, 7);
    mf.get_mine(0, 0);
    return 0;
}
