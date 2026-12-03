use ndarray::{Array2};
use ndarray_conv::{ConvExt, ConvMode, PaddingMode};

pub fn parse_tree_map( lines: &[String]) -> Array2<i32> {

    let n_rows = lines.len();
    let n_cols = lines[0].len();
    let dims = ( n_rows, n_cols);

    let mut tree_map = Array2::<i32>::zeros( dims );

    for ii in 0..n_rows {
        for jj in 0..n_cols {

            let c = lines[ii].chars().nth(jj).unwrap();
            if c == '#' { tree_map[[ ii, jj]] = 1 };
        }
    }

    tree_map
}

pub fn count_tree_squares( tree_map: &Array2<i32>) -> Vec<usize> {

    let n_rows = tree_map.nrows();
    let n_cols = tree_map.ncols();

    let n = std::cmp::min( n_rows, n_cols);
    
    let mut tree_squares = 0;
    let mut tree_squares_rotating = 0;

    for ii in 1 .. n + 1 {
        for shift in 0 .. ii - 1 {

            let dims_ii = ( ii, ii);
            let mut kernel_ii = Array2::<i32>::zeros( dims_ii );

            // Iterating over trees and checking these would be the way to go instead of convolution. Cool animation by rotating the square around the trees?
            let top_left = [ 0, shift];
            let top_right = [ shift, ii - 1];
            let bot_right = [ ii - 1, ii - 1 - shift];
            let bot_left = [ ii - 1 - shift, 0];

            kernel_ii[ top_left ] = 1;
            kernel_ii[ top_right ] = 1;
            kernel_ii[ bot_right ] = 1;
            kernel_ii[ bot_left ] = 1;

            let map_ii = tree_map.conv( &kernel_ii, ConvMode::Valid, PaddingMode::Zeros).unwrap();
            let square_count_ii = map_ii.iter().filter(|&&x| x == 4).count();

            tree_squares_rotating += square_count_ii;
            if shift == 0 { tree_squares += square_count_ii }
        }
    }

    [tree_squares, tree_squares_rotating].to_vec()
}